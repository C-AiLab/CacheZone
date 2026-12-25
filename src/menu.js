// menu.js
// 取出菜单交互：上下选择、Space 多选、Enter 取出、Z zip、Esc 关闭、打字过滤。

const { invoke } = window.__TAURI__.core;

let items = [];
let selectedIdx = 0;
let checked = new Set();
let typingBuffer = '';
let typingTimer = null;

function iconFor(kind, name) {
  if (kind === 'text') return '📝';
  if (kind === 'image') return '🖼️';
  if (kind === 'video') return '🎬';
  const ext = (name.split('.').pop() || '').toLowerCase();
  if (['doc', 'docx', 'pdf', 'txt', 'md'].includes(ext)) return '📄';
  if (['mp3', 'wav', 'flac', 'aac'].includes(ext)) return '🎵';
  if (['zip', 'rar', '7z', 'tar', 'gz'].includes(ext)) return '📦';
  if (['json', 'toml', 'yaml', 'yml', 'xml', 'ini'].includes(ext)) return '⚙️';
  if (['js', 'ts', 'py', 'rs', 'go', 'cpp', 'c', 'java', 'sh'].includes(ext)) return '📜';
  return '📦';
}

function humanizeSize(n) {
  const units = ['B', 'KB', 'MB', 'GB'];
  let i = 0;
  while (n >= 1024 && i < units.length - 1) { n /= 1024; i++; }
  return i === 0 ? `${n} B` : `${n.toFixed(1)} ${units[i]}`;
}

function humanizeTime(ts) {
  const delta = Date.now() / 1000 - ts;
  if (delta < 60) return '刚刚';
  if (delta < 3600) return `${Math.floor(delta / 60)} 分钟前`;
  if (delta < 86400) return `${Math.floor(delta / 3600)} 小时前`;
  if (delta < 86400 * 7) return `${Math.floor(delta / 86400)} 天前`;
  const d = new Date(ts * 1000);
  return `${(d.getMonth() + 1).toString().padStart(2, '0')}-${d.getDate().toString().padStart(2, '0')}`;
}

function render() {
  const container = document.getElementById('items');
  container.innerHTML = '';
  const filtered = typingBuffer
    ? items.filter(it => it.name.toLowerCase().includes(typingBuffer.toLowerCase()))
    : items;
  filtered.forEach((it, i) => {
    const row = document.createElement('div');
    row.className = 'item';
    if (i === selectedIdx) row.classList.add('selected');
    if (checked.has(it.id)) row.classList.add('checked');

    const cb = document.createElement('div');
    cb.className = 'checkbox';
    cb.textContent = '✓';

    const ico = document.createElement('div');
    ico.className = 'icon';
    ico.textContent = iconFor(it.kind, it.name);

    const name = document.createElement('div');
    name.className = 'name' + (it.kind === 'text' ? ' text-preview' : '');
    name.textContent = it.name;

    const meta = document.createElement('div');
    meta.className = 'meta';
    meta.innerHTML = `<div class="size">${humanizeSize(it.size)}</div><div class="time">${humanizeTime(it.last_used_at)}</div>`;

    row.appendChild(cb);
    row.appendChild(ico);
    row.appendChild(name);
    row.appendChild(meta);
    row.addEventListener('mouseenter', () => {
      selectedIdx = i;
      updateSelection();
    });
    row.addEventListener('contextmenu', (e) => {
      e.preventDefault();
      selectedIdx = i;
      toggleCheck();
    });
    container.appendChild(row);
  });
  updateStat();
}

function updateSelection() {
  document.querySelectorAll('.item').forEach((el, i) => {
    el.classList.toggle('selected', i === selectedIdx);
  });
}

function updateStat() {
  const stat = document.getElementById('stat');
  if (checked.size > 0) {
    const checkedItems = items.filter(it => checked.has(it.id));
    const total = checkedItems.reduce((s, it) => s + it.size, 0);
    stat.textContent = `已选 ${checked.size} 项 · ${humanizeSize(total)}`;
  } else {
    stat.textContent = `共 ${items.length} 项`;
  }
}

function moveSelection(delta) {
  const max = items.length - 1;
  selectedIdx = Math.max(0, Math.min(max, selectedIdx + delta));
  updateSelection();
  // 滚动到可见
  const el = document.querySelectorAll('.item')[selectedIdx];
  if (el) el.scrollIntoView({ block: 'nearest' });
}

function toggleCheck() {
  if (selectedIdx < 0 || selectedIdx >= items.length) return;
  const id = items[selectedIdx].id;
  if (checked.has(id)) checked.delete(id);
  else checked.add(id);
  render();
}

function retrieveSelected() {
  let ids;
  if (checked.size > 0) {
    ids = Array.from(checked);
  } else if (selectedIdx >= 0 && selectedIdx < items.length) {
    ids = [items[selectedIdx].id];
  } else {
    return;
  }
  invoke('retrieve_items', { ids }).then(ok => {
    if (ok) close();
  });
}

function zipSelected() {
  let ids;
  if (checked.size > 0) {
    ids = Array.from(checked);
  } else if (selectedIdx >= 0 && selectedIdx < items.length) {
    ids = [items[selectedIdx].id];
  } else {
    return;
  }
  // 强制走 zip 路径：单选也会被打包成 zip
  invoke('retrieve_items', { ids, forceZip: true }).then(ok => {
    if (ok) close();
  });
}

function deleteSelected() {
  let ids;
  if (checked.size > 0) {
    ids = Array.from(checked);
  } else if (selectedIdx >= 0 && selectedIdx < items.length) {
    ids = [items[selectedIdx].id];
  } else {
    return;
  }
  // 逐个删除
  Promise.all(ids.map(id => invoke('delete_item', { id }))).then(() => {
    checked.clear();
    loadItems();
  });
}

function handleTyping(key) {
  if (key.length === 1 && /[a-zA-Z0-9._-]/.test(key)) {
    typingBuffer += key.toLowerCase();
    selectedIdx = 0;
    render();
    resetTypingTimer();
  } else if (key === 'Backspace') {
    typingBuffer = typingBuffer.slice(0, -1);
    selectedIdx = 0;
    render();
    resetTypingTimer();
  }
}

function resetTypingTimer() {
  clearTimeout(typingTimer);
  typingTimer = setTimeout(() => {
    typingBuffer = '';
    render();
  }, 1500);
}

function close() {
  invoke('close_menu');
}

async function loadItems() {
  items = await invoke('list_recent', { limit: 10 });
  selectedIdx = 0;
  checked.clear();
  render();
}

document.addEventListener('keydown', (e) => {
  switch (e.key) {
    case 'ArrowDown':
      e.preventDefault();
      moveSelection(1);
      break;
    case 'ArrowUp':
      e.preventDefault();
      moveSelection(-1);
      break;
    case ' ':
      e.preventDefault();
      toggleCheck();
      break;
    case 'Enter':
      e.preventDefault();
      retrieveSelected();
      break;
    case 'z':
    case 'Z':
      e.preventDefault();
      zipSelected();
      break;
    case 'Delete':
      e.preventDefault();
      deleteSelected();
      break;
    case 'Escape':
      e.preventDefault();
      close();
      break;
    default:
      handleTyping(e.key);
  }
});

// ===== 鼠标拖出（OLE Drag-out）=====
// 按住菜单项左键 + 移动超过 5px → 触发 start_drag_out
// 阈值避免误触：单击仍走原 retrieveSelected 路径（CF_HDROP 剪贴板）
let dragState = null;  // { startX, startY, idx, fired }

document.addEventListener('mousedown', (e) => {
  if (e.button !== 0) return;
  const row = e.target.closest('.item');
  if (!row) return;
  const rows = Array.from(document.querySelectorAll('.item'));
  const idx = rows.indexOf(row);
  if (idx < 0 || idx >= items.length) return;
  dragState = { startX: e.clientX, startY: e.clientY, idx, fired: false };
});

document.addEventListener('mousemove', (e) => {
  if (!dragState || dragState.fired) return;
  const dx = e.clientX - dragState.startX;
  const dy = e.clientY - dragState.startY;
  if (Math.sqrt(dx * dx + dy * dy) < 5) return;  // 阈值 5px

  // 触发真 OLE 拖出
  dragState.fired = true;
  const idx = dragState.idx;
  let ids;
  if (checked.size > 0) {
    // 多选状态：拖出所有勾选项
    ids = Array.from(checked);
  } else {
    ids = [items[idx].id];
  }
  invoke('start_drag_out', { ids }).then(ok => {
    if (ok) {
      // 拖出已开始；菜单会在 mouseup 后关闭
    }
  });
});

document.addEventListener('mouseup', (e) => {
  if (!dragState) return;
  if (!dragState.fired) {
    // 没有触发拖出 = 单击 → 走原 retrieveSelected
    selectedIdx = dragState.idx;
    updateSelection();
    if (checked.size > 0) {
      toggleCheck();
    } else {
      retrieveSelected();
    }
  } else {
    // 拖出结束后关闭菜单
    setTimeout(() => close(), 100);
  }
  dragState = null;
});

// 失焦也关闭
window.addEventListener('blur', () => {
  setTimeout(() => close(), 100);
});

// 初始加载
loadItems();
