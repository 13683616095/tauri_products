const tabsElement = document.getElementById('tabs');
const statusElement = document.getElementById('status');
let lastSignature = '';
let busy = false;
let actionBusy = false;
const invoke = (command, args) => window.__TAURI__.core.invoke(command, args);
async function action(command, id) {
  if (actionBusy) return;
  actionBusy = true;
  try { await invoke(command, {id}); lastSignature = ''; await refresh(); }
  catch (error) { statusElement.textContent = String(error); statusElement.className = 'error'; }
  finally { actionBusy = false; }
}
async function refresh() {
  if (busy) return;
  busy = true;
  try {
    const snapshot = await invoke('tabs_snapshot');
    const signature = JSON.stringify(snapshot);
    if (signature !== lastSignature) {
      lastSignature = signature;
      const scroll = tabsElement.scrollLeft;
      tabsElement.replaceChildren();
      for (const tab of snapshot.tabs) {
        const container = document.createElement('div');
        container.className = 'tab' + (tab.id === snapshot.activeId ? ' active' : '');
        const select = document.createElement('button');
        select.className = 'select'; select.setAttribute('role', 'tab');
        select.setAttribute('aria-selected', String(tab.id === snapshot.activeId));
        select.textContent = (tab.loading ? '◌ ' : '') + (tab.home ? '首页' : tab.title || '新页面');
        select.title = tab.title;
        select.onclick = () => action('tabs_select', tab.id);
        container.append(select);
        if (!tab.home) {
          const close = document.createElement('button'); close.className = 'close';
          close.textContent = '×'; close.setAttribute('aria-label', '关闭 ' + (tab.title || '新页面'));
          close.onclick = () => action('tabs_close', tab.id); container.append(close);
        }
        tabsElement.append(container);
      }
      tabsElement.scrollLeft = scroll;
      const active = snapshot.tabs.find(tab => tab.id === snapshot.activeId);
      statusElement.textContent = snapshot.error || active?.url || '';
      statusElement.className = snapshot.error ? 'error' : '';
    }
  } catch(error) { statusElement.textContent = '标签栏连接失败：' + String(error); statusElement.className = 'error'; }
  finally { busy = false; }
}
refresh(); setInterval(refresh, 500);
