// Your song in the chatbox, with the same options as always.
PX.page({ id: 'music', name: 'Music', art: 'music', group: 'Your chatbox', order: 13, sub: 'Your song and its lyrics in your chatbox', words: 'spotify song lyrics media player', view: (app, s, l) => {
  const has = (id) => s.features.find((f) => f.id === id); const of = [['music', 'Media player'], ['spotify', 'Spotify'], ['lyrics', 'Lyrics']].filter(([id]) => app.schema.some((x) => x.id === id));
  const [m, set] = PX.mem(app, 'music', { tab: has('spotify') && has('spotify').on && !(has('music') && has('music').on) ? 'spotify' : 'music' }); const tab = of.some((x) => x[0] === m.tab) ? m.tab : of[0][0]; const part = has(tab);
  return html`<${Tabs} of=${of} on=${tab} fn=${(t) => set({ tab: t })} />${part && html`<${Card}><${Flip} t="Show it in my chatbox" on=${part.on} fn=${() => app.flip(tab)} /><//>`}<div class="musicold">${app.options(s, l, tab)}</div>`;
} });
PX.css('.musicold .optpage{display:block}.musicold .optbody{max-width:none;padding:0;overflow:visible}');
