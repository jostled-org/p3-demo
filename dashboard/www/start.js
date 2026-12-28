const status = document.getElementById('loading');
try {
  const bytes = Uint8Array.from(atob(document.getElementById('wasm').textContent), c => c.charCodeAt(0));
  await wasm_bindgen({module_or_path: bytes});
  wasm_bindgen.start(document.getElementById('history').textContent);
  status.remove();
} catch (error) {
  status.setAttribute('role', 'alert');
  status.textContent = 'Could not open the capability history. ' + error.message;
}
