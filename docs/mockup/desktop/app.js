/* ==========================================================================
   NPort desktop — behaviour.
   Vanilla ES2020, no build step. State in one object, render top-down.
   Every data source is a stub in data.js — swap for real IPC/HTTP calls.
   ========================================================================== */
(() => {
'use strict';

const NODES = window.NPORT_NODES;
const REQS  = window.NPORT_REQUESTS;
const $  = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => [...r.querySelectorAll(s)];
const bind = k => $(`[data-bind="${k}"]`);
const el = (tag, cls, html) => { const n = document.createElement(tag); if (cls) n.className = cls; if (html != null) n.innerHTML = html; return n; };
const esc = s => String(s).replace(/[&<>"]/g, c => ({ '&':'&amp;', '<':'&lt;', '>':'&gt;', '"':'&quot;' }[c]));

// Set true to render the marketing preview: hides demo chrome + monetisation.
const EMBED = new URLSearchParams(location.search).has('embed');

const S = {
  screen: 'tunnels', theme: 'dark',
  tunnels: window.NPORT_TUNNELS.map(t => ({ ...t })),
  node: 'auto',
  host: 'localhost', port: '3000', sub: 'northloop',
  connecting: false, step: 0,
  sel: 0, tab: 'Request', filter: 'All', live: true,
  opts: [true, false, true], prefs: [true, true, false, true],
  auth: 'out', email: '', code: '', authErr: false,
  adDismissed: false, tray: false, hidden: false, sheet: false, askAgain: true,
  copied: -1, refreshing: false
};

/* --- Derived ------------------------------------------------------------ */
const freeOf   = n => Math.max(0, n.cap - n.used);
const usable   = () => NODES.filter(n => n.status === 'up' && freeOf(n) > 0);
const bestNode = () => usable().slice().sort((a, b) => a.ping - b.ping)[0] || NODES[0];
const active   = () => S.node === 'auto' ? bestNode() : (NODES.find(n => n.id === S.node) || bestNode());
const nodeById = id => NODES.find(n => n.id === id) || NODES[0];
const netFree  = () => S.node === 'auto' ? usable().reduce((s, n) => s + freeOf(n), 0) : freeOf(active());
const subTaken = () => !!S.sub && S.tunnels.some(t => t.sub === S.sub && nodeById(t.node).id === active().id);

const hostKind = () => {
  const h = (S.host || 'localhost').trim();
  if (h === 'localhost' || h === '') return 'local';
  if (/^127\./.test(h)) return 'loopback';
  if (/^(10\.|192\.168\.|172\.(1[6-9]|2\d|3[01])\.)/.test(h)) return 'lan';
  return /^[0-9.]+$/.test(h) ? 'lan' : 'name';
};

const fmt = sec => {
  const h = Math.floor(sec / 3600), m = Math.floor((sec % 3600) / 60), s = sec % 60;
  return h > 0 ? `${h}h ${String(m).padStart(2,'0')}m` : `${String(m).padStart(2,'0')}:${String(s).padStart(2,'0')}`;
};
const pingCls = n => n.status === 'down' ? 'ping--slow' : n.ping < 40 ? 'ping--fast' : n.ping < 100 ? 'ping--mid' : 'ping--slow';
const loadCls = n => { const r = n.used / n.cap; return r >= 1 ? 'load--full' : r > .7 ? 'load--warn' : 'load--ok'; };
const statusCls = s => s >= 500 ? 's-bad' : s >= 400 ? 's-warn' : 's-ok';
const methodCls = m => 'm-' + m.toLowerCase();

const filtered = () => S.filter === 'All' ? REQS
  : S.filter === 'API' ? REQS.filter(r => r.path.indexOf('/api') === 0)
  : S.filter === 'Errors' ? REQS.filter(r => r.status >= 400)
  : REQS.filter(r => r.method !== 'GET');

const TITLES = { tunnels:'Tunnels', new:'New Tunnel', inspector:'Inspector', nodes:'Nodes', history:'History', settings:'Settings' };
const subtitleFor = () => {
  const t = S.tunnels[0];
  return {
    tunnels:  'Pooled across relay nodes · auto-cleanup after 4 hours',
    new:      'Port, name, go',
    inspector: t ? `${t.sub}${nodeById(t.node).suffix} → ${t.host || 'localhost'}:${t.port}` : 'No tunnel running',
    nodes:    'Registered with the control plane · health-checked every 30s',
    history:  'Reopen a tunnel with the same settings',
    settings: '~/.nport/config.json'
  }[S.screen];
};

/* --- Renderers --------------------------------------------------------- */
function renderChrome() {
  document.documentElement.dataset.theme = S.theme;
  $$('[data-theme-set]').forEach(b => {
    const on = b.dataset.themeSet === S.theme;
    b.classList.toggle('is-on', on); b.setAttribute('aria-checked', String(on));
  });
  $$('[data-nav]').forEach(b => { if (b.classList.contains('nav__item')) b.classList.toggle('is-on', b.dataset.nav === S.screen); });
  $$('.screen').forEach(s => s.classList.toggle('is-on', s.dataset.screen === S.screen));

  bind('title').textContent = TITLES[S.screen];
  bind('subtitle').textContent = subtitleFor();
  bind('tunnelCount').textContent = S.tunnels.length;
  bind('reqCount').textContent = REQS.length;
  bind('nodeCount').textContent = usable().length;
  bind('liveCount').textContent = `${S.tunnels.length} live`;
  bind('stars').textContent = window.NPORT_STARS.toLocaleString('en-US');
  bind('stars2').textContent = window.NPORT_STARS.toLocaleString('en-US');

  const cap = NODES.filter(n => n.status !== 'down').reduce((s, n) => s + n.cap, 0);
  const used = NODES.filter(n => n.status !== 'down').reduce((s, n) => s + n.used, 0);
  bind('capLabel').textContent = `${used} of ${cap}`;
  bind('capBar').style.width = (used / cap * 100).toFixed(1) + '%';
  bind('capNote').textContent = S.node === 'auto'
    ? `Auto-routing to ${bestNode().name}. Quota is per node, not per account.`
    : `Pinned to ${active().name}. ${freeOf(active())} of ${active().cap} slots free.`;

  // Sponsored card: never on Settings, never for supporters, never in embed.
  const showAd = !EMBED && !S.adDismissed && S.auth !== 'in' && S.screen !== 'settings' && !S.hidden;
  bind('ad').hidden = !showAd;

  $('.window').hidden = S.hidden;
  $('[data-el="hiddenState"]').hidden = !S.hidden;
  $('[data-el="tray"]').hidden = !S.tray;
  $('[data-el="tray"]').classList.toggle('is-docked', S.hidden);
  $('[data-el="sheet"]').hidden = !S.sheet;
  $('[data-el="scrim"]').hidden = !S.sheet;
  $('.menubar__nport').classList.toggle('is-on', S.tray);

  bind('menubarCount').textContent = S.tunnels.length;
  bind('hiddenStatus').textContent = S.tunnels.length === 1 ? '1 tunnel still running'
    : S.tunnels.length ? `${S.tunnels.length} tunnels still running` : 'All tunnels stopped';
  bind('closeBody').textContent = S.tunnels.length === 1
    ? 'One tunnel is still serving traffic. NPort can stay in the menu bar and keep it alive, or shut it down now.'
    : `${S.tunnels.length} tunnels are still serving traffic. NPort can stay in the menu bar and keep them alive, or shut them down now.`;
  bind('quitBtn').textContent = S.tunnels.length
    ? (S.tunnels.length === 1 ? 'Stop 1 tunnel and quit' : `Stop ${S.tunnels.length} tunnels and quit`) : 'Quit';
  bind('askCheck').classList.toggle('is-on', !S.askAgain);
  bind('askCheck').textContent = S.askAgain ? '' : '✓';
  bind('trayCount').textContent = `${S.tunnels.length} tunnels running`;
}

function renderTunnels() {
  const wrap = bind('tunnelList'); wrap.innerHTML = '';
  S.tunnels.forEach(t => {
    const n = nodeById(t.node);
    const card = el('div', 'tunnel');
    card.innerHTML = `
      <div class="tunnel__row">
        <span class="tunnel__dot"></span>
        <div class="tunnel__body">
          <div class="tunnel__url">
            <span>${esc(t.sub + n.suffix)}</span>
            <button type="button" class="mini" data-copy="${t.id}">${S.copied === t.id ? 'Copied' : 'Copy'}</button>
          </div>
          <div class="tunnel__meta">
            <span>${esc((t.host || 'localhost') + ':' + t.port)}</span>
            <span title="Relay node">⬡ ${esc(n.name)}</span>
            <span>${t.reqs} requests</span>
            <span>${fmt(t.left)} left</span>
          </div>
        </div>
        <div class="tunnel__acts">
          <button type="button" class="act" data-nav="inspector">Inspect</button>
          <button type="button" class="act act--danger" data-stop="${t.id}">Stop</button>
        </div>
      </div>
      <div class="tunnel__bar"><i style="width:${(t.left / 14400 * 100).toFixed(2)}%"></i></div>`;
    wrap.appendChild(card);
  });

  bind('emptySlot').hidden = netFree() === 0;
  bind('freeSlots').textContent = `${netFree()} slots across ${usable().length} nodes`;

  const tl = bind('trayList'); tl.innerHTML = '';
  S.tunnels.forEach(t => {
    const n = nodeById(t.node);
    const row = el('div', 'tray__row');
    row.innerHTML = `<div class="tray__txt">
        <span class="tray__u">${esc(t.sub + n.suffix)}</span>
        <span class="tray__s">:${esc(t.port)} · ${fmt(t.left)} left</span>
      </div>
      <button type="button" class="tray__c" data-copy="${t.id}">${S.copied === t.id ? 'Copied' : 'Copy'}</button>`;
    tl.appendChild(row);
  });
}

function renderNew() {
  $('#host').value = S.host; $('#port').value = S.port; $('#sub').value = S.sub;

  const targets = [
    { label:'localhost:3000',  host:'localhost',    port:'3000', title:'This machine' },
    { label:'localhost:5173',  host:'localhost',    port:'5173', title:'This machine' },
    { label:'127.0.0.1:8080',  host:'127.0.0.1',    port:'8080', title:'Loopback' },
    { label:'192.168.1.42:80', host:'192.168.1.42', port:'80',   title:'Another machine on your LAN' }
  ];
  const tc = bind('targetChips'); tc.innerHTML = '';
  targets.forEach(t => {
    const b = el('button', 'chip' + (S.host === t.host && S.port === t.port ? ' is-on' : ''), esc(t.label));
    b.type = 'button'; b.title = t.title;
    b.onclick = () => { S.host = t.host; S.port = t.port; render(); };
    tc.appendChild(b);
  });

  bind('hostHint').textContent = {
    lan: 'Forwarding to another machine on your network. That host must allow connections from this computer.',
    loopback: 'Loopback address — same as localhost.',
    name: 'Resolved on your network when the tunnel starts.',
    local: 'Point at this machine, or any host your machine can reach — a container, a VM, or another computer on your LAN.'
  }[hostKind()];

  const picker = bind('nodePicker'); picker.innerHTML = '';
  const opts = [{ id:'auto', name:'Automatic', meta:`Fastest node with capacity · now ${bestNode().name}`, plan:null, ping:'auto', off:false, down:false }]
    .concat(NODES.map(n => ({
      id:n.id, name:n.name, plan:n.plan, node:n,
      meta:`${n.region} · ${n.used}/${n.cap} tunnels${n.status === 'down' ? ' · offline' : freeOf(n) === 0 ? ' · full' : ''}`,
      ping: n.status === 'down' ? '—' : n.ping + ' ms',
      off: freeOf(n) === 0 || n.status === 'down', down: n.status === 'down'
    })));

  opts.forEach(o => {
    const on = S.node === o.id;
    const b = el('button', ['radio', on ? 'is-on' : '', o.down ? 'is-down' : ''].filter(Boolean).join(' '));
    b.type = 'button'; if (o.off) b.disabled = true;
    b.innerHTML = `
      <span class="radio__mark"><i></i></span>
      <span class="radio__txt">
        <span class="radio__top">
          <span class="radio__name">${esc(o.name)}</span>
          ${o.plan ? `<span class="badge${o.plan === 'Pro' ? ' badge--pro' : ''}">${esc(o.plan)}</span>` : ''}
        </span>
        <span class="radio__meta">${esc(o.meta)}</span>
      </span>
      <span class="radio__right">
        <span class="ping ${o.node ? pingCls(o.node) : ''}">${esc(o.ping)}</span>
        ${o.node ? `<span class="load ${loadCls(o.node)}"><i style="width:${Math.min(100, o.node.used / o.node.cap * 100)}%"></i></span>` : '<span class="load"></span>'}
      </span>`;
    if (!o.off) b.onclick = () => { S.node = o.id; render(); };
    picker.appendChild(b);
  });

  bind('nodeHint').textContent = S.node === 'auto'
    ? `Auto picks the fastest node with a free slot — right now ${bestNode().name} at ${bestNode().ping} ms.`
    : `Pinned to ${active().name}. Your URL will end in ${active().suffix}.`;

  bind('nodeSuffix').textContent = active().suffix;

  const av = bind('availability');
  av.className = 'hint ' + (!S.sub ? '' : subTaken() ? 'is-bad' : 'is-ok');
  av.innerHTML = `<i></i><span>${!S.sub ? 'A random name will be generated'
    : subTaken() ? `${esc(S.sub + active().suffix)} is already in use on ${esc(active().name)}`
    : `${esc(S.sub + active().suffix)} is available`}</span>`;

  bind('cli').textContent = 'nport ' + (S.port || '8080')
    + (S.sub ? ' -s ' + S.sub : '')
    + (hostKind() === 'local' ? '' : ' -h ' + S.host)
    + (S.node === 'auto' ? '' : ' --node ' + active().id);

  const sb = bind('startBtn');
  sb.textContent = S.connecting ? 'Connecting…' : netFree() === 0 ? 'No slots on this node' : subTaken() ? 'Name already in use' : 'Start Tunnel';
  sb.disabled = S.connecting || netFree() === 0 || subTaken();

  const labels = ['Authenticating with Cloudflare', `Registering with ${active().name}`, 'Publishing DNS record', 'Connection established'];
  const steps = bind('steps'); steps.innerHTML = '';
  labels.forEach((label, i) => {
    const done = S.step > i + 1, isActive = S.connecting && S.step === i + 1;
    const li = el('li', done ? 'is-done' : isActive ? 'is-active' : '');
    li.innerHTML = `<i>${done ? '✓' : ''}</i><span>${esc(label)}</span>`;
    steps.appendChild(li);
  });

  $$('[data-opt]').forEach(b => b.setAttribute('aria-pressed', String(S.opts[+b.dataset.opt])));
}

function renderInspector() {
  const list = filtered();
  const i = Math.min(S.sel, Math.max(0, list.length - 1));
  const sel = list[i] || REQS[0];

  const ol = bind('reqList'); ol.innerHTML = '';
  list.forEach((r, idx) => {
    const b = el('button', 'req' + (idx === i ? ' is-on' : ''));
    b.type = 'button';
    b.innerHTML = `<span class="req__m ${methodCls(r.method)}">${r.method}</span>
      <span class="req__p">${esc(r.path)}</span>
      <span class="req__s ${statusCls(r.status)}">${r.status}</span>
      <span class="req__t">${esc(r.ms)}</span>`;
    b.onclick = () => { S.sel = idx; render(); };
    ol.appendChild(b);
  });

  const m = bind('selMethod');
  m.textContent = sel.method; m.className = 'method ' + methodCls(sel.method);
  bind('selPath').textContent = sel.path;
  bind('selMeta').innerHTML = [`${sel.status} ${sel.statusText}`, sel.ms, sel.size, sel.ip, sel.time]
    .map(x => `<span>${esc(x)}</span>`).join('');

  const rows = S.tab === 'Response'
    ? [['status', `${sel.status} ${sel.statusText}`], ['content-type','application/json; charset=utf-8'], ['x-powered-by','next.js'], ['duration', sel.ms], ['size', sel.size]]
    : S.tab === 'Timing'
    ? [['edge → tunnel','9 ms'], ['tunnel → localhost','2 ms'], ['handler', sel.ms], ['response → edge','4 ms'], ['region','FRA (Frankfurt)']]
    : sel.headers;

  bind('detailRows').innerHTML = rows.map(([k, v]) => `<div><dt>${esc(k)}</dt><dd>${esc(v)}</dd></div>`).join('');
  const ray = (sel.headers.find(h => h[0] === 'cf-ray') || ['', 'n/a'])[1];
  bind('detailBody').textContent = S.tab === 'Timing'
    ? `Total round trip: ${sel.ms}\nCloudflare edge: FRA · cf-ray ${ray}` : sel.body;

  $$('[data-filter]').forEach(b => { const on = b.dataset.filter === S.filter; b.classList.toggle('is-on', on); b.setAttribute('aria-checked', String(on)); });
  $$('[data-tab]').forEach(b => { const on = b.dataset.tab === S.tab; b.classList.toggle('is-on', on); b.setAttribute('aria-selected', String(on)); });
  bind('liveLabel').textContent = S.live ? 'Live' : 'Paused';
  bind('liveDot').classList.toggle('is-paused', !S.live);
}

function renderNodes() {
  bind('nodesOnline').textContent = `${NODES.filter(n => n.status !== 'down').length} of ${NODES.length}`;
  bind('slotsFree').textContent = NODES.filter(n => n.status === 'up').reduce((s, n) => s + freeOf(n), 0);
  bind('bestPing').textContent = bestNode().ping + ' ms';
  bind('discovery').textContent = 'via ' + $('#backend').value.replace(/^https?:\/\//, '');
  bind('recheckBtn').textContent = S.refreshing ? 'Pinging…' : 'Re-check all';

  const wrap = bind('nodeList'); wrap.innerHTML = '';
  NODES.forEach(n => {
    const full = freeOf(n) === 0, down = n.status === 'down', off = full || down;
    const on = active().id === n.id && !off;
    const row = el('div', 'node' + (on ? ' is-on' : ''));
    row.style.opacity = down ? '.5' : '1';
    row.innerHTML = `
      <span class="node__dot node__dot--${down ? 'down' : full ? 'full' : 'up'}"></span>
      <div class="node__id">
        <span class="node__top">
          <span class="node__name">${esc(n.name)}</span>
          <span class="badge${n.plan === 'Pro' ? ' badge--pro' : ''}">${esc(n.plan)}</span>
          ${on ? '<span class="badge badge--live">In use</span>' : ''}
        </span>
        <span class="node__api">${esc(n.api)}</span>
      </div>
      <div class="node__col node__col--region"><span class="node__k">Region</span><span class="node__v">${esc(n.region)}</span></div>
      <div class="node__col node__col--ping"><span class="node__k">Latency</span><span class="node__v ${pingCls(n)}">${down ? '—' : n.ping + ' ms'}</span></div>
      <div class="node__col node__col--load">
        <span class="node__usage"><span>Tunnels</span><b>${n.used} / ${n.cap}</b></span>
        <span class="meter ${loadCls(n)}"><i style="width:${Math.min(100, n.used / n.cap * 100)}%"></i></span>
      </div>
      <button type="button" class="node__btn"${off ? ' disabled' : ''}>${down ? 'Offline' : full ? 'At capacity' : on ? 'Selected' : 'Use node'}</button>`;
    if (!off) row.querySelector('.node__btn').onclick = () => { S.node = n.id; S.screen = 'new'; render(); };
    wrap.appendChild(row);
  });
}

function renderHistory() {
  bind('presets').innerHTML = window.NPORT_PRESETS.map(p => `
    <div class="preset">
      <div class="preset__txt"><span class="preset__n">${esc(p.name)}</span><span class="preset__d">${esc(p.detail)}</span></div>
      <button type="button" class="mini" data-nav="new">Start</button>
    </div>`).join('');

  bind('history').innerHTML = window.NPORT_HISTORY.map(h => `
    <div class="tr">
      <span class="tr__u">${esc(h.url)}</span>
      <span class="tr__c tr__c--port">:${esc(h.port)}</span>
      <span class="tr__c tr__c--reqs">${esc(h.reqs)} reqs</span>
      <span class="tr__c tr__c--when">${esc(h.when)}</span>
      <button type="button" class="tr__a" data-nav="new">Reopen</button>
    </div>`).join('');
}

function renderSettings() {
  $$('[data-pref]').forEach(b => b.setAttribute('aria-pressed', String(S.prefs[+b.dataset.pref])));

  const box = bind('auth');
  box.className = 'card auth' + (S.auth === 'in' ? ' is-in' : '');
  if (S.auth === 'out') {
    box.innerHTML = `
      <div class="group">
        <span class="auth__t">Already bought a coffee?</span>
        <span class="auth__d">Enter the email you donated with. We'll send a one-time code and hide sponsored cards on this machine. No password, no account to manage.</span>
      </div>
      <div class="auth__row">
        <input class="input" type="email" placeholder="you@example.com" value="${esc(S.email)}" data-in="email" />
        <button type="button" class="btn btn--primary" data-act="send-code"${/.+@.+\..+/.test(S.email) ? '' : ' disabled'}>Send code</button>
      </div>`;
  } else if (S.auth === 'code') {
    box.innerHTML = `
      <div class="group">
        <span class="auth__t">Enter the 6-digit code</span>
        <span class="auth__d">Sent to ${esc(S.email)}. It expires in 10 minutes.</span>
      </div>
      <div class="auth__row">
        <input class="input mono auth__code" placeholder="000000" inputmode="numeric" value="${esc(S.code)}" data-in="code" />
        <button type="button" class="btn btn--primary" data-act="verify">Verify</button>
        <button type="button" class="btn btn--secondary" data-act="reset-auth">Use another email</button>
      </div>
      <span class="auth__d"${S.authErr ? ' style="color:var(--np-red)"' : ''}>${S.authErr
        ? 'That code did not match. Check the latest email and try again.'
        : "No code? Check spam, or make sure it's the address you paid with."}</span>`;
  } else {
    box.innerHTML = `
      <span class="auth__tick">✓</span>
      <div class="group" style="flex:1 1 240px;min-width:0">
        <span class="auth__t">Signed in as ${esc(S.email)}</span>
        <span class="auth__d">Supporter since March 2026 · sponsored cards are hidden everywhere.</span>
      </div>
      <button type="button" class="mini" data-act="reset-auth">Sign out</button>`;
  }
}

function render() {
  renderChrome(); renderTunnels(); renderNew();
  renderInspector(); renderNodes(); renderHistory(); renderSettings();
}

/* --- Actions ----------------------------------------------------------- */
function startTunnel() {
  if (S.connecting || netFree() === 0 || subTaken()) return;
  S.connecting = true; S.step = 1; render();
  const node = active().id;
  const advance = n => setTimeout(() => {
    if (n <= 4) { S.step = n; render(); advance(n + 1); }
    else {
      S.connecting = false; S.step = 0; S.screen = 'tunnels';
      S.tunnels.push({ id: Date.now(), sub: S.sub || 'user-' + Math.floor(1000 + Math.random() * 8999),
        host: S.host || 'localhost', port: S.port, node, reqs: 0, left: 14400 });
      render();
    }
  }, 620);
  advance(2);
}

const flashCopy = id => { S.copied = id; render(); setTimeout(() => { S.copied = -1; render(); }, 1400); };

document.addEventListener('click', e => {
  const t = e.target.closest('[data-nav],[data-act],[data-copy],[data-stop],[data-opt],[data-pref],[data-filter],[data-tab],[data-theme-set],[data-lang]');
  if (!t) return;
  const d = t.dataset;

  if (d.nav)       { S.screen = d.nav; S.tray = false; }
  if (d.themeSet)  S.theme = d.themeSet;
  if (d.filter)    { S.filter = d.filter; S.sel = 0; }
  if (d.tab)       S.tab = d.tab;
  if (d.opt  != null) S.opts[+d.opt] = !S.opts[+d.opt];
  if (d.pref != null) S.prefs[+d.pref] = !S.prefs[+d.pref];
  if (d.lang) $$('[data-lang]').forEach(b => { const on = b === t; b.classList.toggle('is-on', on); b.setAttribute('aria-checked', String(on)); });
  if (d.copy)      return flashCopy(+d.copy);
  if (d.stop)      S.tunnels = S.tunnels.filter(x => x.id !== +d.stop);

  switch (d.act) {
    case 'start': return startTunnel();
    case 'live': S.live = !S.live; break;
    case 'replay': t.textContent = 'Replayed'; setTimeout(() => { t.textContent = 'Replay'; }, 1400); return;
    case 'tray': S.tray = !S.tray; break;
    case 'onboarding': $('[data-el="onboard"]').hidden = false; return;
    case 'finish-onboarding': $('[data-el="onboard"]').hidden = true; return;
    case 'dismiss-ad': S.adDismissed = true; break;
    case 'close': if (S.tunnels.length && S.askAgain) S.sheet = true; else { S.hidden = true; S.tray = false; } break;
    case 'ask-again': S.askAgain = !S.askAgain; break;
    case 'keep': S.sheet = false; S.hidden = true; S.tray = true; break;
    case 'quit': S.sheet = false; S.hidden = true; S.tray = false; S.tunnels = []; break;
    case 'reopen': S.hidden = false; S.tray = false; break;
    case 'recheck':
      if (S.refreshing) return;
      S.refreshing = true; render();
      setTimeout(() => { S.refreshing = false; render(); }, 900);
      return;
    case 'send-code':
      if (!/.+@.+\..+/.test(S.email)) return;
      S.auth = 'code'; S.code = ''; break;
    case 'verify':
      if (S.code.length < 6) return;
      if (S.code === '000000') S.authErr = true;
      else { S.auth = 'in'; S.adDismissed = true; S.authErr = false; }
      break;
    case 'reset-auth': S.auth = 'out'; S.code = ''; S.authErr = false; break;
  }
  render();
});

$('[data-el="scrim"]').addEventListener('click', () => { S.sheet = false; render(); });

document.addEventListener('input', e => {
  const id = e.target.id, d = e.target.dataset.in;
  if (id === 'host') S.host = e.target.value.replace(/[^a-z0-9.\-]/gi, '').toLowerCase();
  else if (id === 'port') S.port = e.target.value.replace(/[^0-9]/g, '').slice(0, 5);
  else if (id === 'sub') S.sub = e.target.value.replace(/[^a-z0-9-]/gi, '').toLowerCase();
  else if (d === 'email') { S.email = e.target.value; return; }   // no re-render: keeps focus
  else if (d === 'code') { S.code = e.target.value.replace(/[^0-9]/g, '').slice(0, 6); S.authErr = false; return; }
  else return;
  const pos = e.target.selectionStart;
  render();
  const again = $('#' + id); if (again) { again.focus(); try { again.setSelectionRange(pos, pos); } catch (_) {} }
});

// Countdown. In the real app this comes from the node, not a local clock.
setInterval(() => {
  let changed = false;
  S.tunnels.forEach(t => { if (t.left > 0) { t.left--; changed = true; } });
  if (changed && !S.hidden) { renderTunnels(); }
}, 1000);

if (EMBED) document.body.classList.add('is-embed');
render();
})();
