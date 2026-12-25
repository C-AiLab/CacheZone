// toast.js
// 接收 Rust 端通过 eval("window.__showToast(...)") 传来的消息并显示。
window.__showToast = function(message) {
  const el = document.getElementById('toast');
  el.textContent = message;
};
