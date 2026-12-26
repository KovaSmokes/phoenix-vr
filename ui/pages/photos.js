// Photos, worlds, portals, videos and people, all read from files on this PC.
PX.css(`.phgrid{display:grid;grid-template-columns:repeat(auto-fill,minmax(210px,1fr));gap:12px}.phone{display:block;text-align:left;min-width:0;border-radius:12px}.phpic{display:grid;place-items:center;aspect-ratio:16/9;border-radius:11px;background:var(--field);color:var(--dim);font-size:14px;overflow:hidden;text-align:center;padding:0}.phpic img{width:100%;height:100%;object-fit:cover;display:block}.phone:hover .phpic{box-shadow:0 0 0 2px var(--accent)}.phname{padding:7px 2px 0;font-size:14.5px;font-weight:500;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.phtime{padding:0 2px;font-size:14px;color:var(--dim)}
.phbig{border-radius:12px;background:var(--field);display:grid;place-items:center;min-height:200px;overflow:hidden;color:var(--dim)}.phbig img{display:block;max-width:100%;max-height:58vh}.shade:has(.phbig) .sheet{width:min(100%,900px)}
.phday{margin:4px 0 0;font-size:17px}.phtop{display:flex;flex-wrap:wrap;gap:10px;align-items:center}.phtop input{flex:1 1 220px;max-width:420px}.phrow .grow{min-width:0}.phrow b{display:block;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.phrow small{overflow-wrap:anywhere}.phrow .phlen{color:var(--dim);font-size:14px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;max-width:42%}.phfoot{display:flex;flex-wrap:wrap;gap:10px;align-items:center}`);
const photosPart = (at) => new Date(at * 1000);
const photosTime = (at) => photosPart(at).toLocaleTimeString([], { timeZone: 'UTC', hour: 'numeric', minute: '2-digit' });
// The PC's own clock, counted the same way the log does.
const photosNow = () => { const d = new Date(); return Math.floor(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate(), d.getHours(), d.getMinutes(), d.getSeconds()) / 1000); };
const photosDay = (at, now = photosNow()) => {
  const day = (x) => Math.floor(x / 86400); const h = Math.floor(now / 3600) % 24; const ago = day(now) - day(at);
  if (h >= 18 || h < 5) { const from = (day(now) - (h < 5 ? 1 : 0)) * 86400 + 18 * 3600; if (at >= from && at <= now + 60) return 'Tonight'; }
  if (ago === 0) return 'Today'; if (ago === 1) return 'Yesterday';
  return photosPart(at).toLocaleDateString([], { timeZone: 'UTC', weekday: 'long', month: 'long', day: 'numeric', ...(photosPart(at).getUTCFullYear() !== photosPart(now).getUTCFullYear() ? { year: 'numeric' } : {}) });
};
const photosLong = (secs) => { const m = Math.round(secs / 60); return m < 1 ? 'under 1 min' : m < 60 ? m + ' min' : Math.floor(m / 60) + ' h' + (m % 60 ? ' ' + (m % 60) + ' min' : ''); };
const photosDays = (rows) => rows.reduce((a, r) => { const d = photosDay(r.at); const l = a[a.length - 1]; if (l && l[0] === d) l[1].push(r); else a.push([d, [r]]); return a; }, []);
// The log only has the link, so the name is made from that.
const photosVideo = (u) => {
  try {
    const x = new URL(u.replace(/^rtspt?:/i, 'http:')); const host = x.hostname.replace(/^(www|m)\./, ''); const yt = /(^|\.)youtube\.com$|^youtu\.be$/.test(host);
    if (yt) return ['YouTube', 'Video ' + (x.searchParams.get('v') || x.pathname.split('/').filter(Boolean).pop() || '')];
    let last = x.pathname.split('/').filter(Boolean).pop() || ''; try { last = decodeURIComponent(last); } catch (e) { /* stays as it is */ }
    last = last.replace(/\.(mp4|m3u8|webm|mkv|mp3|ogg|ts)$/i, '').replace(/[-_+]+/g, ' ').trim();
    return [host, last && last.length < 80 ? last : host];
  } catch (e) { return ['Video', 'Video']; }
};
const photosTabs = [['photos', 'Photos'], ['worlds', 'Worlds'], ['portals', 'Portals'], ['videos', 'Videos'], ['people', 'People']];

class PhotosPage extends Component {
  componentDidMount() { this.ask(); this.t = setInterval(() => this.ask(), 2500); }
  componentDidUpdate() { const k = JSON.stringify(this.want()); if (k !== this.k) { clearTimeout(this.w); this.k = k; this.w = setTimeout(() => this.ask(), 120); } }
  componentWillUnmount() { clearInterval(this.t); clearTimeout(this.w); }
  want() { const m = this.props.m; return { tab: m.tab, find: m.find, by: m.by, page: m.page, all: m.all }; }
  ask() { this.props.app.doX('trips', 'view', this.want()); }
  render({ app, m, set }) {
    const cfg = app.x('trips'); const live = app.xl('trips') || {}; const v = live.view || {}; const hide = app.x('shell').hide;
    const world = (w) => (hide && w ? 'Hidden world' : w || 'World not known'); const act = (what, more) => app.doX('trips', what, more);
    const wipe = m.wipe && html`<${Sheet} small t="Clear your history?" close=${() => set({ wipe: false })}><p>This removes every world, portal, video and name kept here. It cannot be undone. Your photos stay where they are.</p><div class="row wrap"><button class="btn light" onClick=${() => { act('clear'); set({ wipe: false, page: 0 }); }}>Clear it all</button><button class="btn" onClick=${() => set({ wipe: false })}>Keep it</button></div><//>`;
    if (!cfg.on) return html`<${Empty} act="Turn on" fn=${() => app.setX('trips', { on: true })}>See your VRChat photos next to the worlds you took them in, and find worlds and videos again. It is read from VRChat’s own files, stays on this PC and needs no sign-in. It starts with what VRChat’s log still remembers.<//>
      ${v.kept > 0 && html`<${Card} t="Kept from before" d="Nothing new is added while this is off."><div class="phfoot"><span class="grow">${v.kept} ${v.kept === 1 ? 'entry is' : 'entries are'} still on this PC.</span><button class="btn line sm" onClick=${() => set({ wipe: true })}>Clear history</button></div>${live.msg && html`<p class="small muted" role="status">${live.msg}</p>`}<//>`}${wipe}`;
    const fits = v.tab === m.tab && v.by === m.by; const go = (tab) => set({ tab, page: 0, find: '' });
    const open = (r) => html`<button class="btn line sm" disabled=${!r.id} title=${r.id ? 'Opens the world’s page on vrchat.com' : 'The log did not say which world this was'} onClick=${() => act('world', { id: r.id })}>Open again</button>`;
    const link = (r) => html`<button class="btn line sm" aria-label=${'Copy link to ' + photosVideo(r.text)[1]} onClick=${() => copy(app, r.text, 'Link copied')}>Copy link</button>`;
    const line = (key, t, d, len, end) => html`<div class="line phrow" key=${key}><div class="grow"><b title=${t}>${t}</b>${d && html`<small>${d}</small>`}</div>${len && html`<span class="phlen">${len}</span>`}${end}</div>`;
    const visit = (r, short) => line('w' + r.at + r.world, world(r.world), short ? '' : [photosTime(r.at), r.met > 0 && (r.met === 1 ? '1 person met' : r.met + ' people met')].filter(Boolean).join(' · '), r.now ? 'Here now, ' + photosLong(r.secs) : photosLong(r.secs), open(r));
    const video = (r, short) => { const [from, name] = photosVideo(r.text); return line('v' + r.at + r.text, hide ? 'Hidden video' : name, [hide ? '' : from, short ? '' : photosTime(r.at), !short && world(r.world)].filter(Boolean).join(' · '), short ? world(r.world) : '', link(r)); };
    const days = (fn) => photosDays(v.rows || []).map(([d, rows]) => html`<${Card} key=${d + rows[0].at} t=${d}>${rows.map((r) => fn(r))}<//>`);
    const none = { worlds: 'No worlds yet. Go somewhere in VRChat and it shows up here.', portals: 'No portals yet. When somebody opens one near you, the time and world are kept.', videos: 'No videos yet. When a video player in a world plays something, its link is kept.', people: cfg.people ? 'Nobody yet. People you share a world with show up here.' : 'Names are not being kept. You can turn that on below.' };
    const pages = Math.ceil((v.total || 0) / (v.size || 40)); const pager = m.tab !== 'photos' && fits && pages > 1 && html`<div class="row"><button class="btn sm" disabled=${m.page < 1} onClick=${() => set({ page: m.page - 1 })}>Newer</button><span class="muted small">Page ${m.page + 1} of ${pages}</span><button class="btn sm" disabled=${m.page + 1 >= pages} onClick=${() => set({ page: m.page + 1 })}>Older</button></div>`;
    const list = () => {
      if (!(v.rows || []).length) return m.page > 0 ? html`<${Empty} act="Back to the start" fn=${() => set({ page: 0 })}>Nothing on this page.<//>` : html`<${Empty}>${m.find.trim() ? 'Nothing found for “' + m.find.trim() + '”.' : v.busy ? 'Reading VRChat’s log. This takes a moment the first time.' : none[m.tab]}<//>`;
      if (m.tab === 'worlds' && m.by) return html`<${Card} t="Most time first">${v.rows.map((r) => line('b' + (r.id || r.world), world(r.world), (r.times === 1 ? '1 visit' : r.times + ' visits') + ' · last ' + photosDay(r.at).replace(/^(Tonight|Today|Yesterday)$/, (x) => x.toLowerCase()), photosLong(r.secs), open(r)))}<//>`;
      if (m.tab === 'worlds') return days((r) => visit(r));
      if (m.tab === 'portals') return days((r) => line('p' + r.at, 'Portal in ' + world(r.world), r.then ? 'You went on to ' + world(r.then) : '', photosTime(r.at)));
      if (m.tab === 'videos') return days((r) => video(r));
      return html`<${Card} t="People you met" d="Names only, newest first.">${v.rows.map((r) => line('n' + r.text, hide ? 'Hidden name' : r.text, 'Last in ' + world(r.world) + (r.times > 1 ? ' · met ' + r.times + ' times' : ''), photosDay(r.at) + ', ' + photosTime(r.at)))}<//>`;
    };
    const shot = (p) => html`<button class="phone" key=${p.i} aria-label=${'Photo from ' + world(p.world) + ', ' + photosTime(p.at)} onClick=${() => { set({ pic: p }); act('big', { i: p.i }); }}><span class="phpic">${p.ok === 1 ? html`<img src=${'photo/' + p.i} alt="" loading="lazy" />` : p.ok === 2 ? 'No preview' : ''}</span><div class="phname">${world(p.world)}</div><div class="phtime">${photosTime(p.at)}</div></button>`;
    const photos = () => {
      const list = v.photos || [];
      return html`${list.length ? photosDays(list).map(([d, rows]) => html`<section key=${d + rows[0].at}><h2 class="phday" style="margin-bottom:10px">${d}</h2><div class="phgrid">${rows.map(shot)}</div></section>`) : html`<${Empty} act=${v.note || m.find.trim() ? '' : 'Open the photo folder'} fn=${() => act('folders')}>${m.find.trim() ? 'No photos from “' + m.find.trim() + '”.' : v.note ? 'VRChat’s photo folder is not there yet. Take a photo with the camera in VRChat first.' : 'No photos yet. Take one with the camera in VRChat and it shows up here.'}<//>`}
        ${(v.total > 8 || m.all) && html`<div class="row"><button class="btn sm" onClick=${() => set({ all: !m.all })}>${m.all ? 'Show fewer' : v.total >= 120 ? 'Show the newest 120' : 'Show all ' + v.total}</button><button class="btn sm" onClick=${() => act('folders')}>Open the photo folder</button></div>`}
        ${!m.find.trim() && html`<div class="cardpair"><${Card} t="Worlds" d="No sign-in needed." end=${v.worlds > 4 && html`<button class="btn sm" onClick=${() => go('worlds')}>See all</button>`}>${(v.recent || []).length ? v.recent.map((r) => visit(r, true)) : html`<p class="muted">${v.busy ? 'Reading VRChat’s log…' : none.worlds}</p>`}<//>
        <${Card} t="Videos that played" d="Find that song again." end=${v.videos > 4 && html`<button class="btn sm" onClick=${() => go('videos')}>See all</button>`}>${(v.played || []).length ? v.played.map((r) => video(r, true)) : html`<p class="muted">${none.videos}</p>`}<//></div>`}`;
    };
    const p = m.pic; const seen = p && ((v.photos || []).find((x) => x.i === p.i) || p);
    return html`<${Tabs} of=${photosTabs} on=${m.tab} fn=${go} />
      <div class="phtop"><${Text} v=${m.find} fn=${(find) => set({ find, page: 0 })} max=${60} label="Search this list" hint=${{ photos: 'Search photos by world', worlds: 'Search worlds', portals: 'Search by world', videos: 'Search by world or link', people: 'Search people or worlds' }[m.tab]} />${m.tab === 'worlds' && html`<${Seg} label="How to list worlds" of=${[[false, 'Each visit'], [true, 'By world']]} on=${m.by} fn=${(by) => set({ by, page: 0 })} />`}${pager}</div>
      ${!fits ? html`<${Empty}>One moment…<//>` : m.tab === 'photos' ? photos() : list()}
      ${fits && m.tab !== 'photos' && (v.rows || []).length > 12 && pager}
      <${Card} t="What is kept" d="Only on this PC. Nothing is sent anywhere, and your photos are never changed.">
        <${Flip} t="Keep my history" d="Worlds, portals and videos from VRChat’s log. Off pauses it and puts this page away." on=${cfg.on} fn=${(on) => app.setX('trips', { on })} />
        <${Flip} t="Remember who I met" d="Names and times only." on=${cfg.people} fn=${(people) => app.setX('trips', { people })} />
        <div class="phfoot" style="margin-top:12px"><button class="btn sm" disabled=${!v.kept} onClick=${() => act('export')}>Export as a spreadsheet</button><button class="btn sm" disabled=${!v.kept} onClick=${() => set({ wipe: true })}>Clear history</button><span class="small muted" role="status">${live.msg || (v.kept ? v.kept + (v.kept === 1 ? ' entry' : ' entries') : '')}</span></div><//>
      ${p && html`<${Sheet} t=${world(p.world)} close=${() => set({ pic: null })}><div class="phbig">${v.big === p.i ? html`<img src=${'photo/' + p.i + 'b'} alt=${'Photo from ' + world(p.world)} />` : seen.ok === 1 ? html`<img src=${'photo/' + p.i} style="width:100%" alt=${'Photo from ' + world(p.world)} />` : seen.ok === 2 ? 'No preview. You can still open it.' : 'One moment…'}</div><div class="row wrap"><span class="grow muted">${photosDay(p.at)}, ${photosTime(p.at)}</span><button class="btn light" onClick=${() => act('open', { i: p.i })}>Open photo</button><button class="btn" onClick=${() => act('folder', { i: p.i })}>Show in folder</button></div><//>`}${wipe}`;
  }
}
PX.page({ id: 'photos', name: 'Photos and worlds', art: 'photo', group: 'VRChat', order: 30, pc: true, sub: 'Where you have been, read from your own PC', words: 'screenshots pictures history portal video people met csv export', view: (app) => { const [m, set] = PX.mem(app, 'photos', { tab: 'photos', find: '', by: false, page: 0, all: false, pic: null, wipe: false }); return html`<${PhotosPage} app=${app} m=${m} set=${set} tick=${app.state.l} />`; } });
PX.find((app) => photosTabs.slice(1).map(([id, name]) => ({ name: { worlds: 'Worlds I visited', portals: 'Portals', videos: 'Videos that played', people: 'People I met' }[id], note: 'Photos and worlds', words: name + ' history', go: () => { PX.mem(app, 'photos', {})[1]({ tab: id, page: 0, find: '' }); app.setState({ tab: 'photos' }); } })));
