const byId = id => document.getElementById(id);
const fileInput = byId('file');
const editor = byId('markdown');
const drop = byId('drop');
let file;
let worker;

function status(message) { byId('status').textContent = message; }
const assistant = byId('assistant');
function react(state, message) {
  // Replay a gesture even when the same action happens twice in a row.
  if (assistant.dataset.state === state) {
    assistant.removeAttribute('data-state');
    void assistant.offsetWidth;
  }
  assistant.dataset.state = state;
  byId('assistant-message').textContent = message;
}

document.querySelector('.visitor-pass').addEventListener('click', () => {
  if (!worker) react('download', 'Your badge download started!');
});

function count() {
  const words = editor.value.trim().split(/\s+/u).filter(Boolean).length;
  byId('count').textContent = words === 1 ? '1 word' : words.toLocaleString() + ' words';
}
function selectFile(next) {
  if (!next) return;
  worker?.terminate();
  worker = undefined;
  file = next;
  editor.value = '';
  editor.hidden = true;
  byId('empty').hidden = false;
  byId('copy').disabled = byId('download').disabled = true;
  byId('convert').disabled = false;
  byId('filename').textContent = file.name;
  byId('details').textContent = new Intl.NumberFormat(undefined, {maximumFractionDigits:1}).format(file.size / 1024) + ' KB';
  byId('choose').textContent = 'Change PDF';
  byId('count').textContent = '';
  status('Ready to convert');
  react('selected', 'Got it! Ready to convert.');
}
byId('choose').onclick = () => fileInput.click();
fileInput.onchange = () => { selectFile(fileInput.files[0]); fileInput.value = ''; };
drop.ondragover = event => { event.preventDefault(); drop.classList.add('over'); };
drop.ondragleave = () => drop.classList.remove('over');
drop.ondrop = event => {
  event.preventDefault();
  drop.classList.remove('over');
  selectFile(event.dataTransfer.files[0]);
};
byId('convert').onclick = () => {
  byId('convert').disabled = true;
  status('Converting PDF…');
  react('working', 'Reading your PDF…');
  const running = new Worker('./worker.js');
  worker = running;
  function finish() {
    running.terminate();
    worker = undefined;
    byId('convert').disabled = false;
  }
  running.onmessage = ({data}) => {
    if (running !== worker) return;
    finish();
    if (data.error) {
      status(data.error);
      react('error', 'Try another PDF.');
      return;
    }
    editor.value = data.markdown;
    editor.hidden = false;
    byId('empty').hidden = true;
    byId('copy').disabled = byId('download').disabled = false;
    count();
    react('ready', editor.value.trim() ? 'Your Markdown is ready!' : 'This PDF has no text.');
    status(editor.value.trim() ? 'Conversion complete' : 'No extractable text found in this PDF.');
  };
  running.onerror = () => {
    if (running !== worker) return;
    finish();
    react('error', 'Please try again.');
    status('Could not run the converter. Reload the page and try again.');
  };
  running.postMessage(file);
};
editor.oninput = count;
byId('copy').onclick = async () => {
  try { await navigator.clipboard.writeText(editor.value); status('Markdown copied'); }
  catch { editor.focus(); editor.select(); status('Text selected. Use your device’s copy command.'); }
};
byId('download').onclick = () => {
  const url = URL.createObjectURL(new Blob([editor.value], {type:'text/markdown;charset=utf-8'}));
  const link = document.createElement('a');
  link.href = url;
  link.download = (file.name.replace(/\.[^.]+$/, '') || 'converted') + '.md';
  link.click();
  react('download', 'Markdown download started!');
  setTimeout(() => URL.revokeObjectURL(url), 1000);
};
