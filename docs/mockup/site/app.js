/* ==========================================================================
   NPort marketing site — behaviour. Vanilla ES2020, no build step.
   ========================================================================== */
(() => {
'use strict';

const $ = s => document.querySelector(s);
const bind = k => document.querySelector(`[data-bind="${k}"]`);
const esc = s => String(s).replace(/[&<>"]/g, c => ({ '&':'&amp;', '<':'&lt;', '>':'&gt;', '"':'&quot;' }[c]));

const STARS = 494;

// Native install commands. Swap if your distribution channels differ
// (Scoop instead of winget, a curl script or AppImage for Linux).
const INSTALL = {
  'macOS':   'brew install --cask nport',
  'Windows': 'winget install nport',
  'Linux':   'sudo apt install nport'
};

const FEATURES = [
  ['Live request inspector', "Method, status, timing, headers and body for every request — and replay any of them without re-triggering the sender."],
  ['Pooled relay capacity',  'Tunnels run on a pool of independent relay nodes. NPort picks the fastest one with a free slot.'],
  ['Custom subdomains',      'Always yours, no paid tier gating the URL you want.'],
  ['Forward anywhere',       'localhost, a loopback address, a container, or another machine on your LAN.'],
  ['Bring your own backend', 'Point NPort at your own Cloudflare Worker and the shared infrastructure drops out entirely.'],
  ['Automatic HTTPS',        'SSL terminated at the edge. WebSocket and Server-Sent Events pass straight through.'],
  ['Menu bar control',       'Copy a URL or stop a tunnel without leaving whatever you were doing.'],
  ['The CLI, still there',   'Every control mirrors a flag. Copy the equivalent command straight out of the app.']
];

const COMPARE = [
  ['Price',                  '100% free',  'Free tier limited'],
  ['Custom subdomains',      'Always',     'Paid only'],
  ['Account required',       'No',         'Yes'],
  ['Request inspector',      'Built in',   'Built in'],
  ['Forward to a LAN host',  'Yes',        'Yes'],
  ['Self-hostable backend',  'Yes',        'No'],
  ['Open source',            'MIT',        'Proprietary']
];

const detectOS = () => {
  const p = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || '';
  if (/win/i.test(p)) return 'Windows';
  if (/linux|x11/i.test(p)) return 'Linux';
  return 'macOS';
};

const S = { os: detectOS(), copied: false };

/* --- Render ------------------------------------------------------------- */
function renderOS() {
  // One OS selector only: the download buttons themselves. The detected
  // platform is the primary button; the install command follows it.
  const all = ['macOS', 'Windows', 'Linux'];
  bind('downloads').innerHTML = [S.os].concat(all.filter(o => o !== S.os))
    .map((o, i) => i === 0
      ? `<a class="btn btn--primary" href="#download">Download for ${esc(o)}</a>`
      : `<button type="button" class="btn btn--glass" data-os="${esc(o)}">${esc(o)}</button>`)
    .join('');
  bind('installCmd').textContent = INSTALL[S.os];
  bind('ctaDownload').textContent = `Download for ${S.os}`;
  bind('copyLabel').textContent = S.copied ? 'Copied' : 'Copy';
}

function renderStatic() {
  bind('starLine').textContent = `${STARS.toLocaleString('en-US')} stars on GitHub · MIT licensed`;
  bind('starNum').textContent = STARS.toLocaleString('en-US');
  bind('features').innerHTML = FEATURES
    .map(([t, d]) => `<article class="feat"><h3>${esc(t)}</h3><p>${esc(d)}</p></article>`).join('');
  bind('compare').innerHTML = COMPARE
    .map(([k, a, b]) => `<div class="cmp__row"><span class="cmp__k">${esc(k)}</span><span class="cmp__a">${esc(a)}</span><span class="cmp__b">${esc(b)}</span></div>`).join('');
}

// The app preview is authored at its real window size (1200×756) and scaled
// down to whatever width the container has, so the ratio always matches.
function scaleFrame() {
  const box = $('[data-el="scaler"]');
  const frame = box.querySelector('iframe');
  const scale = Math.min(1, box.clientWidth / 1200);
  frame.style.transform = `scale(${scale})`;
  box.style.height = Math.round(756 * scale) + 'px';
}

/* --- Events ------------------------------------------------------------- */
document.addEventListener('click', e => {
  const osBtn = e.target.closest('[data-os]');
  if (osBtn) { S.os = osBtn.dataset.os; renderOS(); return; }

  if (e.target.closest('[data-act="copy"]')) {
    const cmd = INSTALL[S.os];
    if (navigator.clipboard) navigator.clipboard.writeText(cmd).catch(() => {});
    S.copied = true; renderOS();
    setTimeout(() => { S.copied = false; renderOS(); }, 1400);
  }
});

window.addEventListener('resize', scaleFrame);

renderStatic();
renderOS();
scaleFrame();
})();
