const tabsElement = document.getElementById('tabs');
const statusElement = document.getElementById('status');
const announcement = document.getElementById('announcement');
const entries = new Map();
let lastSignature = '';
let activeId = '';
let busy = false;
let actionBusy = false;
let actionError = '';
let displayedError = '';
const invoke = (command, args) => window.__TAURI__.core.invoke(command, args);

function showError(message) {
  const next = message || '';
  if (next === displayedError) return;
  displayedError = next;
  statusElement.hidden = !displayedError;
  statusElement.title = displayedError;
  statusElement.setAttribute('aria-label', displayedError ? '标签栏提示：' + displayedError : '查看标签栏提示');
  announcement.textContent = displayedError;
}
statusElement.onclick = () => { if (displayedError) window.alert(displayedError); };

async function action(command, id, focusContent) {
  if (actionBusy) return;
  actionBusy = true;
  try {
    await invoke(command, {id, focusContent});
    actionError = '';
    lastSignature = '';
    await refresh();
  } catch (error) {
    actionError = String(error);
    showError(actionError);
  }
  finally { actionBusy = false; }
}

function createEntry(tab) {
  const container = document.createElement('div');
  container.className = 'tab';
  container.dataset.tabId = tab.id;
  const select = document.createElement('button');
  select.type = 'button';
  select.className = 'select';
  select.setAttribute('role', 'tab');
  select.onclick = event => action('tabs_select', tab.id, event.detail > 0);
  container.append(select);
  let close;
  if (!tab.home) {
    close = document.createElement('button');
    close.type = 'button';
    close.className = 'close';
    close.textContent = '×';
    close.onclick = event => action('tabs_close', tab.id, event.detail > 0);
    container.append(close);
  }
  return {container, select, close};
}

function render(snapshot) {
  const focused = document.activeElement;
  const ownedFocus = document.hasFocus() && tabsElement.contains(focused);
  const activeChanged = activeId !== snapshot.activeId;
  const ids = new Set(snapshot.tabs.map(tab => tab.id));
  for (const [id, entry] of entries) {
    if (!ids.has(id)) { entry.container.remove(); entries.delete(id); }
  }
  let cursor = tabsElement.firstElementChild;
  for (const tab of snapshot.tabs) {
    let entry = entries.get(tab.id);
    if (!entry) { entry = createEntry(tab); entries.set(tab.id, entry); }
    const selected = tab.id === snapshot.activeId;
    const title = tab.title || '新页面';
    entry.container.className = 'tab' + (selected ? ' active' : '');
    entry.select.setAttribute('aria-selected', String(selected));
    entry.select.tabIndex = selected ? 0 : -1;
    entry.select.textContent = (tab.loading ? '◌ ' : '') + (tab.home ? '首页' : title);
    entry.select.title = title + (tab.url ? '\n' + tab.url : '');
    if (entry.close) entry.close.setAttribute('aria-label', '关闭 ' + title);
    // Re-inserting a focused existing node can blur it, even in the same parent.
    // Leave unchanged nodes in place for background title/loading updates.
    if (entry.container !== cursor) tabsElement.insertBefore(entry.container, cursor);
    cursor = entry.container.nextElementSibling;
  }
  activeId = snapshot.activeId;
  const active = entries.get(activeId);
  if (ownedFocus && document.activeElement !== focused) {
    const target = focused.isConnected ? focused : active?.select;
    target?.focus({preventScroll:true});
  }
  if (activeChanged) active?.container.scrollIntoView({block:'nearest', inline:'nearest'});
}

async function refresh() {
  if (busy) return;
  busy = true;
  try {
    const snapshot = await invoke('tabs_snapshot');
    const signature = JSON.stringify(snapshot);
    if (signature !== lastSignature) { render(snapshot); lastSignature = signature; }
    showError(actionError || snapshot.error || '');
  } catch(error) { showError('标签栏连接失败：' + String(error)); }
  finally { busy = false; }
}

tabsElement.addEventListener('keydown', event => {
  const button = event.target.closest('[role="tab"]');
  if (!button || !['ArrowLeft','ArrowRight','Home','End'].includes(event.key)) return;
  event.preventDefault();
  if (actionBusy) return;
  const ordered = [...entries.values()];
  const index = ordered.findIndex(entry => entry.select === button);
  const next = event.key === 'Home' ? 0 : event.key === 'End' ? ordered.length - 1
    : (index + (event.key === 'ArrowRight' ? 1 : -1) + ordered.length) % ordered.length;
  const entry = ordered[next];
  if (entry) { entry.select.focus({preventScroll:true}); action('tabs_select', entry.container.dataset.tabId, false); }
});
tabsElement.addEventListener('wheel', event => {
  if (tabsElement.scrollWidth <= tabsElement.clientWidth) return;
  event.preventDefault();
  const unit = event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? tabsElement.clientWidth : 1;
  tabsElement.scrollLeft += (event.deltaX || event.deltaY) * unit;
}, {passive:false});

refresh();
setInterval(refresh, 500);
