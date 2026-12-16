// Loaded only when the server browser is visible. Practice stays available
// even on a static copy of the game with no matchmaking service.
import { lobbyLabel } from './party.mjs';

const modes = { teams:'Team deathmatch', free:'Free for all' };
const short = { teams:'TDM', free:'FFA' };
const code = row => '#' + row.id.slice(-6);
const fields = ['id','name','mode','players','open'];

export function listings(data) {
  const ids = new Set();
  if (!Array.isArray(data) || data.length > 4096 || !data.every(row => {
    if (!lobbyLabel(row) || ids.has(row.id) || !Object.keys(row).every(k => fields.includes(k)) ||
        !Object.hasOwn(modes,row.mode) || !Number.isInteger(row.players) || !Number.isInteger(row.open) ||
        row.players < 1 || row.open < 1 || row.players + row.open > 8) return false;
    ids.add(row.id);
    return true;
  })) throw Error('invalid lobby list; fix: refresh the server browser');
  return data.sort((a,b) => b.players-a.players || a.name.localeCompare(b.name) || a.id.localeCompare(b.id));
}

export function search(rooms, query, mode) {
  const needle = query.trim().toLowerCase();
  return rooms.filter(row => (!mode || row.mode === mode) &&
    [row.name,code(row),modes[row.mode],short[row.mode]].some(s => s.toLowerCase().includes(needle)));
}

// One request at a time. A late result cannot overwrite a newer search or
// bring back the browser after the player joins a match.
export function watch(update, read = fetch) {
  let shown = false, request, timer;
  function cancel() {
    clearTimeout(timer);
    request?.abort();
    request = undefined;
  }
  async function refresh() {
    if (!shown || request) return;
    clearTimeout(timer);
    const current = request = new AbortController();
    const timeout = setTimeout(() => current.abort(), 4500);
    let rows = null;
    try {
      const response = await read('/lobbies', { cache:'no-store', signal:current.signal, redirect:'error' });
      if (response.ok && response.headers.get('content-type')?.includes('application/json')) {
        rows = listings(await response.json());
      }
    } catch { /* Keep the offline actions visible and retry on the next refresh. */ }
    finally { clearTimeout(timeout); }
    if (request !== current) return;
    request = undefined;
    update(rows);
    timer = setTimeout(refresh, 5000);
  }
  return {
    refresh,
    show(visible) {
      if (visible === shown) return;
      shown = visible;
      if (!shown) return cancel();
      update(undefined);
      refresh();
    },
  };
}

export function directory($, join) {
  const input = $('#serverSearch'), filter = $('#serverMode'), list = $('#serverList');
  const count = $('#serverCount'), next = $('#nextServers'), previous = $('#prevServers');
  const size = 5;
  let rows, page = 0, last;
  function rowButton(row) {
    const button = document.createElement('button');
    button.className = 'matchRow';
    button.dataset.id = row.id;
    button.dataset.mode = row.mode;
    button.setAttribute('aria-label', 'Join ' + row.name + ', ' + modes[row.mode] + ', ' + row.open + ' open');
    function add(parent, tag, text) {
      const node = document.createElement(tag);
      node.textContent = text;
      parent.append(node);
      return node;
    }
    const label = add(button, 'span', '');
    add(label, 'strong', row.name);
    add(label, 'small', code(row) + '  ·  ' + modes[row.mode]);
    const seats = add(button, 'span', row.players + ' / 8');
    add(seats, 'small', row.open + ' open');
    add(button, 'b', 'Join');
    button.onclick = () => join({type:'enter',id:row.id,mode:row.mode});
    return button;
  }
  function render() {
    const matches = search(rows ?? [], input.value, filter.value);
    const pages = Math.max(1,Math.ceil(matches.length/size));
    page = Math.max(0, Math.min(page, pages-1));
    const visible = matches.slice(page*size, (page+1)*size);
    const signature = JSON.stringify([visible, page, matches.length, rows?.length, rows === null]);
    if (last === signature) return;
    last = signature;
    const focused = document.activeElement;
    const selection = list.contains(focused) && focused.dataset.id;
    const buttons = visible.map(rowButton);
    list.replaceChildren(...buttons);
    if (selection) (buttons.find(b => b.dataset.id === selection) ?? input).focus({preventScroll:true});
    list.hidden = !visible.length;
    $('#serverEmpty').hidden = !!visible.length;
    $('#resetServers').hidden = !rows?.length;
    $('#serverPager').hidden = pages <= 1;
    previous.disabled = page === 0;
    next.disabled = page === pages-1;
    $('#serverPage').textContent = (page+1) + ' / ' + pages;
    count.textContent = !rows ? (rows === null ? 'Offline' : 'Searching') :
      matches.length + (matches.length === 1 ? ' lobby' : ' lobbies');
    count.dataset.live = String(!!rows);
    if (visible.length) return;
    const [title, detail] = rows === undefined ? ['Finding lobbies…','Checking for open seats.'] :
      rows === null ? ['Server list unavailable','Check your connection and refresh, or practice with bots.'] :
      rows.length ? ['No matches','Try a different name, code or mode.'] :
      ['No open lobbies','Host a public lobby to let other players join you.'];
    $('#emptyTitle').textContent = title;
    $('#emptyDetail').textContent = detail;
  }
  function first() { page = 0; render(); }
  input.oninput = filter.onchange = first;
  previous.onclick = () => { page--; render(); };
  next.onclick = () => { page++; render(); };
  $('#resetServers').onclick = () => { input.value = filter.value = ''; first(); input.focus(); };
  const browser = watch(value => { rows = value; render(); });
  $('#refreshServers').onclick = async () => {
    const refresh = $('#refreshServers');
    refresh.disabled = true;
    try { await browser.refresh(); } finally { refresh.disabled = false; }
  };
  return browser;
}
