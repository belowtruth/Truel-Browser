const preview = document.querySelector('.preview');
const themes = document.querySelectorAll('.picker button');
const dateFormat = new Intl.DateTimeFormat('en-US', {
  weekday: 'long', month: 'long', day: 'numeric'
});

function updateClock() {
  const now = new Date();
  document.getElementById('date').textContent = dateFormat.format(now);
  document.querySelector('time').textContent =
    String(now.getHours()).padStart(2, '0') + ':' + String(now.getMinutes()).padStart(2, '0');
}
updateClock();
setInterval(updateClock, 1000);

themes.forEach(button => button.addEventListener('click', () => {
  themes.forEach(other => other.setAttribute('aria-pressed', String(other === button)));
  const name = button.textContent.trim();
  preview.dataset.mode = name;
  preview.setAttribute('aria-label', 'Truel’s new tab page in the ' + name + ' theme');
}));

document.querySelector('.copy').addEventListener('click', async function () {
  const code = document.querySelector('code');
  try {
    await navigator.clipboard.writeText(code.textContent);
    this.textContent = 'Copied';
  } catch {
    const range = document.createRange();
    range.selectNodeContents(code);
    const selection = getSelection();
    selection.removeAllRanges();
    selection.addRange(range);
    this.textContent = 'Selected. Press Ctrl+C to copy.';
  }
});
