// settings.js
// 设置面板交互：加载配置 → 双向绑定 → 保存 → 重建边缘。

const { invoke } = window.__TAURI__.core;

let config = null;
let stats = null;

function switchPanel(name) {
  document.querySelectorAll('.sidebar .item').forEach(el => el.classList.remove('active'));
  document.querySelectorAll('.panel').forEach(el => el.classList.remove('active'));
  const trigger = document.querySelector(`.sidebar .item[data-panel="${name}"]`);
  const panel = document.getElementById(`panel-${name}`);
  if (trigger) trigger.classList.add('active');
  if (panel) panel.classList.add('active');
}

document.querySelectorAll('.sidebar .item').forEach(el => {
  el.addEventListener('click', () => switchPanel(el.dataset.panel));
});

function humanizeSize(n) {
  const units = ['B', 'KB', 'MB', 'GB'];
  let i = 0;
  while (n >= 1024 && i < units.length - 1) { n /= 1024; i++; }
  return i === 0 ? `${n} B` : `${n.toFixed(1)} ${units[i]}`;
}

function bindSwitch(el, field) {
  const getNested = (obj, path) => path.split('.').reduce((o, k) => o?.[k], obj);
  const setNested = (obj, path, val) => {
    const parts = path.split('.');
    let o = obj;
    for (let i = 0; i < parts.length - 1; i++) o = o[parts[i]];
    o[parts[parts.length - 1]] = val;
  };

  if (getNested(config, field)) el.classList.add('on');
  else el.classList.remove('on');

  el.onclick = () => {
    el.classList.toggle('on');
    setNested(config, field, el.classList.contains('on'));
    debouncedSave();
  };
}

function bindRange(el, field) {
  const divide = parseFloat(el.dataset.divide || '1');
  const val = divide === 100
    ? Math.round(getField(config, field) * 100)
    : getField(config, field);
  el.value = val;
  const valSpan = document.getElementById(`val-${field}`);
  if (valSpan) {
    valSpan.textContent = divide === 100 ? `${val}%` : val;
  }
  el.oninput = () => {
    const v = parseInt(el.value);
    if (valSpan) valSpan.textContent = divide === 100 ? `${v}%` : v;
    setField(config, field, divide === 100 ? v / 100 : v);
    debouncedSave();
  };
}

function bindNumber(el, field) {
  el.value = getField(config, field);
  el.onchange = () => {
    setField(config, field, parseInt(el.value) || 0);
    debouncedSave();
  };
}

function bindText(el, field) {
  el.value = getField(config, field);
  // 热键录制：点击后按下任意组合键写入
  el.addEventListener('focus', () => {
    el.dataset.recording = '1';
    el.value = '按下组合键…';
  });
  el.addEventListener('blur', () => {
    delete el.dataset.recording;
    el.value = getField(config, field);
  });
  el.addEventListener('keydown', (e) => {
    if (el.dataset.recording !== '1') return;
    e.preventDefault();
    e.stopPropagation();
    if (['Control', 'Shift', 'Alt', 'Meta'].includes(e.key)) return;
    const parts = [];
    if (e.ctrlKey) parts.push('Ctrl');
    if (e.shiftKey) parts.push('Shift');
    if (e.altKey) parts.push('Alt');
    if (e.metaKey) parts.push('Win');
    let keyName = e.key;
    if (e.key === ',') keyName = 'Comma';
    else if (e.key === '.') keyName = 'Period';
    else if (e.key === ' ') keyName = 'Space';
    else if (e.key === 'Tab') keyName = 'Tab';
    else if (e.key === 'Enter') keyName = 'Enter';
    else if (e.key === 'Escape') {
      el.blur();
      return;
    }
    else if (e.key.length === 1) keyName = e.key.toUpperCase();
    parts.push(keyName);
    const combo = parts.join('+');
    el.value = combo;
    setField(config, field, combo);
    debouncedSave();
    el.blur();
  });
}

function getField(obj, path) {
  return path.split('.').reduce((o, k) => o?.[k], obj);
}
function setField(obj, path, val) {
  const parts = path.split('.');
  let o = obj;
  for (let i = 0; i < parts.length - 1; i++) o = o[parts[i]];
  o[parts[parts.length - 1]] = val;
}

let saveTimer = null;
function debouncedSave() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(save, 300);
}

async function save() {
  await invoke('save_config', { config });
  // 配置变更后重建边缘窗口
  await invoke('rebuild_edges');
}

async function load() {
  config = await invoke('get_config');
  stats = await invoke('get_stats');

  // 绑定所有 data-field 元素
  document.querySelectorAll('[data-field]').forEach(el => {
    const field = el.dataset.field;
    if (el.classList.contains('switch')) bindSwitch(el, field);
    else if (el.type === 'range') bindRange(el, field);
    else if (el.type === 'number') bindNumber(el, field);
    else if (el.type === 'text') bindText(el, field);
  });

  // 显示存储信息
  const dir = document.getElementById('items-dir');
  if (dir) dir.textContent = stats.items_dir;
  const aboutDir = document.getElementById('about-dir');
  if (aboutDir) aboutDir.textContent = stats.items_dir;
  const statsInfo = document.getElementById('stats-info');
  if (statsInfo) {
    statsInfo.textContent = `${humanizeSize(stats.total_size)} / ${humanizeSize(stats.max_total_size)} (${stats.total_count} 项)`;
  }
}

document.getElementById('btn-open-dir').addEventListener('click', () => {
  invoke('open_items_dir');
});

document.getElementById('btn-clear-all').addEventListener('click', async () => {
  if (!confirm('确定清空全部缓存？此操作不可恢复。')) return;
  const count = await invoke('clear_all');
  alert(`已清空 ${count} 项`);
  load();
});

document.getElementById('btn-quit').addEventListener('click', () => {
  // 退出整个进程
  window.__TAURI__.core.invoke('close_settings');
  // 通过触发 Ctrl+Shift+Q 退出 - 这里直接调 exit 不易，让用户用快捷键
  // 实际上设置窗口关闭后，进程仍在；要退出按 Ctrl+Shift+Q
  alert('设置窗口已关闭。要退出程序，请按 Ctrl+Shift+Q');
});

load();
