import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {JSDOM} from 'jsdom';

const html = readFileSync(new URL('../dist/tabs.html', import.meta.url), 'utf8');
const script = readFileSync(new URL('../dist/tabs.js', import.meta.url), 'utf8');
const flush = () => new Promise(resolve => setImmediate(resolve));

async function shell(t) {
  const dom = new JSDOM(html, {url:'http://tauri.localhost/tabs.html', runScripts:'outside-only'});
  t.after(() => dom.window.close());
  const {window} = dom;
  const state = {
    tabs:[
      {id:'tab-home',title:'AIMIX',url:'https://web.aimix.pro/?source=360',loading:false,home:true},
      {id:'tab-1',title:'订单',url:'https://example.com/pay?order=123#result',loading:false,home:false},
      {id:'tab-2',title:'帮助',url:'https://example.com/help',loading:false,home:false}
    ], activeId:'tab-home', error:null
  };
  const calls=[], scrolled=[], alerts=[];
  let poll, failure;
  window.setInterval = callback => {poll=callback;return 1};
  window.HTMLElement.prototype.scrollIntoView = function(){scrolled.push(this)};
  window.alert = value => alerts.push(value);
  window.__TAURI__ = {core:{invoke:async(command,args) => {
    calls.push({command,args:structuredClone(args)});
    if(command==='tabs_snapshot')return structuredClone(state);
    if(failure)throw failure;
    if(command==='tabs_select'){state.activeId=args.id;state.error=null;return}
    if(command==='tabs_close'){
      state.tabs=state.tabs.filter(tab=>tab.id!==args.id);
      if(state.activeId===args.id)state.activeId='tab-home';
      state.error=null;return;
    }
    throw Error('Unexpected command '+command);
  }}};
  window.eval(script);
  await flush();
  return {
    window,document:window.document,state,calls,scrolled,alerts,
    fail(value){failure=value},
    async poll(){await poll();await flush()},
    tab(title){return [...window.document.querySelectorAll('[role="tab"]')].find(button=>button.textContent.includes(title))}
  };
}

test('background title updates preserve the focused tab button and user scroll', async t=>{
  const s=await shell(t);
  const order=s.tab('订单');order.focus();
  const tabs=s.document.getElementById('tabs');tabs.scrollLeft=117;
  s.scrolled.length=0;
  s.state.tabs[2].title='帮助已加载';
  await s.poll();
  assert.equal(s.document.activeElement,order);
  assert.equal(s.tab('订单'),order);
  assert.equal(tabs.scrollLeft,117);
  assert.equal(s.scrolled.length,0);
});

test('an active tab change scrolls the selected tab into view', async t=>{
  const s=await shell(t);s.scrolled.length=0;
  s.state.activeId='tab-2';await s.poll();
  assert.equal(s.tab('帮助').getAttribute('aria-selected'),'true');
  assert.equal(s.scrolled.at(-1),s.tab('帮助').closest('.tab'));
});

test('hover text includes the full address and untrusted titles stay plain text', async t=>{
  const s=await shell(t);
  s.state.tabs[1].title='<img src=x onerror=alert(1)>';
  await s.poll();
  const order=s.tab('<img');
  assert.equal(order.title,'<img src=x onerror=alert(1)>\nhttps://example.com/pay?order=123#result');
  assert.equal(s.document.querySelector('img'),null);
  assert.equal(s.document.getElementById('status').hidden,true);
  assert.equal(s.document.querySelector('[role="tab"]').textContent,'首页');
});

test('keyboard arrows select adjacent tabs without handing focus to content', async t=>{
  const s=await shell(t);const home=s.tab('首页');home.focus();
  home.dispatchEvent(new s.window.KeyboardEvent('keydown',{key:'ArrowRight',bubbles:true,cancelable:true}));
  await flush();
  assert.equal(s.state.activeId,'tab-1');
  assert.equal(s.document.activeElement,s.tab('订单'));
  assert.deepEqual(s.calls.find(call=>call.command==='tabs_select')?.args,{id:'tab-1',focusContent:false});
});

test('closing a keyboard-focused active tab restores focus to the remaining active tab', async t=>{
  const s=await shell(t);s.state.activeId='tab-1';await s.poll();
  const close=s.document.querySelector('[aria-label="关闭 订单"]');close.focus();close.click();
  await flush();
  assert.equal(s.tab('订单'),undefined);
  assert.equal(s.document.activeElement,s.tab('首页'));
  assert.deepEqual(s.calls.find(call=>call.command==='tabs_close')?.args,{id:'tab-1',focusContent:false});
});

test('pointer selection asks the native backend to focus the selected content', async t=>{
  const s=await shell(t);
  s.tab('订单').dispatchEvent(new s.window.MouseEvent('click',{bubbles:true,detail:1}));
  await flush();
  assert.deepEqual(s.calls.find(call=>call.command==='tabs_select')?.args,{id:'tab-1',focusContent:true});
});

test('errors remain discoverable without a permanent address row and clear on recovery', async t=>{
  const s=await shell(t);s.fail('达到页面上限，请关闭部分标签');
  s.tab('订单').click();await flush();
  const status=s.document.getElementById('status');
  assert.equal(status.hidden,false);
  assert.match(status.title,/达到页面上限/);
  status.click();assert.deepEqual(s.alerts,['达到页面上限，请关闭部分标签']);
  await s.poll();assert.equal(status.hidden,false);
  s.fail(null);s.tab('订单').click();await flush();
  assert.equal(status.hidden,true);
});
