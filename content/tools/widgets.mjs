// The built-in widgets: node content/tools/widgets.mjs
// They only use the standard palette names, so they suit any theme.
import { DISPLAY, TEXT, DIN, MONO, SERIF, analog, apps, card, center, disc, gauge, glass, graph, icon, image, launcher, linear, media, month, moving, music, note, pet, pill, right, save, shape, solid, text } from './kit.mjs';

const both = linear(90, '$accent', '$accent2');
const LIST = [
  // ---- clocks -----------------------------------------------------------
  ['big-clock', 'Big Clock', 'clock', 'The time, large and light, with the date below.', [420, 180], [
    text([0, 0, 420, 128], '{time:HH:mm}', [DISPLAY, 116, 250], '$text', { spacing: -3 }),
    text([6, 132, 414, 36], '{date:dddd, d MMMM}', [TEXT, 24, 500], '$text')]],
  ['analog', 'Analog Clock', 'clock', 'A glass dial with a sweeping second hand.', [220, 220], [
    analog([0, 0, 220, 220], glass()), center([70, 142, 80, 22], '{date:ddd d}', [TEXT, 13, 600], '$muted')]],
  ['stacked-clock', 'Stacked Clock', 'clock', 'Hours over minutes in tall figures.', [210, 300], [
    text([0, 0, 210, 136], '{time:HH}', [DIN, 150, 700], '$text'), text([0, 132, 210, 136], '{time:mm}', [DIN, 150, 700], '$accent'),
    text([4, 270, 206, 28], '{date:ddd d MMM}', [DIN, 20, 400], '$text', { spacing: 2 })]],
  ['flip-clock', 'Flip Clock', 'clock', 'Two cards, like the old station boards.', [312, 160], [
    ...[[0, 'HH'], [160, 'mm']].flatMap(([x, f]) => [
      shape([x, 0, 152, 160], linear(180, '#2B2D36', '#1C1D24'), 20, { shadow: { color: '#00000066', blur: 18, y: 6 } }),
      center([x, 0, 152, 160], `{time:${f}}`, [DIN, 112, 600], '#F5F6FA'), shape([x, 79, 152, 2], '#0B0C10')])]],
  ['day-ring', 'Day Ring', 'clock', 'A ring that fills as the day goes by.', [220, 220], [
    disc([0, 0, 220, 220], glass()), gauge([14, 14, 192, 192], '{day.percent}', 'ring', both, 12),
    center([30, 74, 160, 52], '{time:HH:mm}', [DISPLAY, 44, 600]), center([30, 126, 160, 22], '{day.percent:0}% of today', [TEXT, 13, 500], '$muted')]],
  ['world-clock', 'World Clock', 'clock', 'Three places at once. Offsets do not follow summer time.', [360, 128], [
    card(360, 128), ...[0, 1, 2].flatMap((i) => [
      center([16 + i * 112, 20, 104, 22], `{prop.city${i + 1}}`, [TEXT, 14, 500], '$muted'),
      center([16 + i * 112, 44, 104, 40], `{time@prop.zone${i + 1}:HH:mm}`, [DISPLAY, 32, 600]),
      center([16 + i * 112, 86, 104, 22], `{time@prop.zone${i + 1}:ddd}`, [TEXT, 13, 400], '$muted')]),
    ...[128, 240].map((x) => shape([x, 28, 1, 72], '$muted', 0, { opacity: 0.35 }))],
    { props: { city1: 'Dubai', zone1: 4, city2: 'Singapore', zone2: 8, city3: 'Tokyo', zone3: 9 } }],
  ['word-date', 'Date Poster', 'clock', 'The weekday as a headline.', [460, 170], [
    text([0, 0, 460, 96], '{date:dddd}', [SERIF, 76, 400], '$text', { italic: true }),
    shape([4, 104, 64, 4], '$accent', 2), text([4, 118, 456, 40], '{date:d MMMM yyyy}', [SERIF, 26, 400])]],

  // ---- calendar and time left ------------------------------------------
  ['calendar', 'Calendar', 'productivity', 'This month at a glance.', [300, 320], [
    card(300, 320), text([24, 18, 200, 36], '{date:MMMM}', [DISPLAY, 24, 700]), right([196, 18, 80, 36], '{date:yyyy}', [DISPLAY, 18, 400], '$muted'),
    month([18, 62, 264, 240], [TEXT, 14, 500])]],
  ['tear-off', 'Tear-off Calendar', 'productivity', 'One page for each day.', [180, 210], [
    shape([0, 0, 180, 210], '#FFFFFF', 18, { shadow: { color: '#00000055', blur: 24, y: 8 } }), shape([0, 0, 180, 52], '$accent', 18), shape([0, 30, 180, 22], '$accent'),
    center([0, 8, 180, 38], '{date:MMMM}', [TEXT, 18, 700], '#FFFFFF'), center([0, 56, 180, 104], '{date:d}', [DISPLAY, 92, 700], '#1B1D26'),
    center([0, 164, 180, 28], '{date:dddd}', [TEXT, 16, 500], '#5A5F70')]],
  ['countdown', 'Countdown', 'productivity', 'Days until something you look forward to.', [260, 150], [
    card(260, 150), text([24, 18, 212, 24], '{prop.name}', [TEXT, 16, 600], '$muted'), text([24, 42, 140, 68], '{until@prop.date:d}', [DISPLAY, 60, 700], both),
    right([150, 70, 86, 28], 'days to go', [TEXT, 15, 500]), text([24, 112, 212, 22], '{until@prop.date:d\'d\' h\'h\' m\'m\'}', [TEXT, 13, 400], '$muted')],
    { props: { name: 'New Year', date: '01-01' } }],
  ['year-progress', 'Year Progress', 'productivity', 'How much of the year is behind you.', [340, 104], [
    card(340, 104), text([24, 16, 180, 28], '{date:yyyy}', [DISPLAY, 20, 700]), right([176, 16, 140, 28], '{year.percent:0.0}%', [DISPLAY, 20, 600], '$accent'),
    gauge([24, 52, 292, 12], '{year.percent}', 'segments', both, 8), text([24, 72, 292, 22], '{year.daysLeft} days left', [TEXT, 13, 400], '$muted')]],
  ['greeting', 'Greeting', 'productivity', 'Says hello, whatever the hour.', [480, 110], [
    text([0, 0, 480, 60], '{greeting}, {user}', [DISPLAY, 42, 600]), text([2, 62, 478, 32], 'It is {date:dddd}, {time:HH:mm}.', [TEXT, 20, 400])]],
  ['quote', 'Daily Line', 'productivity', 'A new short thought every day.', [400, 130], [
    shape([0, 12, 4, 100], '$accent', 2), text([24, 0, 376, 124], '{quote}', [SERIF, 26, 400], '$text', { italic: true })]],
  ['sticky-note', 'Sticky Note', 'productivity', 'Type on it. Your text stays on this PC.', [240, 240], [
    shape([0, 0, 240, 240], linear(170, '#FFE98A', '#FFD75E'), 6, { shadow: { color: '#00000044', blur: 20, y: 8 } }),
    shape([80, -10, 80, 26], '#FFFFFF88', 2, { rotation: -2 }), note([20, 28, 200, 192], 'Write something down…', [TEXT, 17, 500], '#4A3B10')], { rotation: -1.5 }],
  ['shortcuts', 'Shortcuts', 'productivity', 'Your favourite places in one tray.', [268, 188], [
    card(268, 188), launcher([14, 14, 240, 160], apps('files browser mail photos notes calculator terminal settings'), 48, 4)]],

  // ---- system --------------------------------------------------------------
  ['system-rings', 'System Rings', 'system', 'Processor, memory and graphics at a glance.', [360, 150], [
    card(360, 150), ...[['CPU', 'cpu', '$accent'], ['RAM', 'ram', '$accent2'], ['GPU', 'gpu', both]].flatMap(([label, source, ink], i) => [
      gauge([24 + i * 112, 18, 88, 88], `{${source}.percent}`, 'ring', ink, 9), center([24 + i * 112, 42, 88, 40], `{${source}.percent:0|--}`, [DISPLAY, 24, 600]),
      center([24 + i * 112, 112, 88, 22], label, [TEXT, 13, 600], '$muted')])]],
  ['cpu-graph', 'Processor Graph', 'system', 'The last minute of work.', [320, 150], [
    card(320, 150), icon([22, 20, 20, 20], 'E950', '$accent'), text([50, 16, 150, 28], 'Processor', [TEXT, 15, 600]), right([200, 16, 98, 28], '{cpu.percent:0}%', [DISPLAY, 22, 600]),
    graph([20, 54, 280, 78], '{cpu.percent}', 'area', both)]],
  ['storage', 'Storage', 'system', 'How full your drive is.', [320, 112], [
    card(320, 112), icon([22, 20, 20, 20], 'EDA2', '$accent2'), text([50, 16, 150, 28], 'Storage', [TEXT, 15, 600]), right([170, 16, 128, 28], '{disk.free:size} free', [TEXT, 14, 500], '$muted'),
    gauge([22, 56, 276, 12], '{disk.percent}', 'bar', both), text([22, 76, 276, 22], '{disk.used:size} of {disk.total:size} used', [TEXT, 13, 400], '$muted')]],
  ['network', 'Network', 'system', 'What is coming in and going out.', [280, 112], [
    card(280, 112), icon([24, 20, 18, 18], 'E701', '$accent'), text([50, 16, 206, 26], '{net.name|Offline}', [TEXT, 14, 600]),
    icon([24, 60, 18, 18], 'E896', '$accent2'), text([48, 54, 86, 30], '{net.down:rate|--}', [DISPLAY, 16, 600]), icon([146, 60, 18, 18], 'E898', '$accent'), text([170, 54, 98, 30], '{net.up:rate|--}', [DISPLAY, 16, 600])]],
  ['battery', 'Battery', 'system', 'Charge, drawn as a battery.', [220, 104], [
    card(220, 104), shape([24, 24, 86, 42], null, 12, { stroke: ['$text', 3] }), shape([112, 37, 6, 16], '$text', 3), gauge([30, 30, 74, 30], '{battery.percent}', 'bar', both),
    text([134, 22, 76, 44], '{battery.percent:0|--}%', [DISPLAY, 26, 600]), text([24, 74, 172, 20], '{battery.charging:Charging/On battery|No battery}', [TEXT, 13, 400], '$muted')]],
  ['status-line', 'Status Line', 'system', 'One quiet row of numbers.', [560, 44], [
    pill([0, 0, 560, 44], glass()), center([20, 0, 520, 44], 'CPU {cpu.percent:0}%    RAM {ram.percent:0}%    {disk.free:size} free    up {uptime:h\'h\' mm\'m\'}', [TEXT, 15, 500])]],
  ['terminal-stats', 'Terminal', 'system', 'For people who like a prompt.', [380, 206], [
    card(380, 206, 10, solid('#0C0F14E6'), { stroke: ['#FFFFFF22', 1] }), ...['#FF6058', '#FFBD2E', '#28C840'].map((c, i) => disc([16 + i * 18, 14, 11, 11], c)),
    text([18, 38, 344, 154], '{user}@{pc} ~\nuptime  {uptime:d\'d\' hh:mm:ss}\ncpu     {cpu.percent:0.0} %\nmemory  {ram.used:size} / {ram.total:size}\ndisk    {disk.free:size} free\ndown    {net.down:rate|--}', [MONO, 15, 400], '#9BE8B4', { valign: 'top' })]],

  // ---- music ---------------------------------------------------------------
  ['now-playing', 'Now Playing', 'media', 'Cover, title and controls.', [380, 140], [
    card(380, 140), image([16, 16, 108, 108], '{media.art|builtin:image/vinyl}', 14), text([142, 18, 222, 28], '{media.title|Nothing playing}', [DISPLAY, 19, 600]),
    text([142, 44, 222, 22], '{media.artist|Play something nice}', [TEXT, 14, 400], '$muted'), gauge([142, 76, 220, 6], '{media.percent}', 'bar', both),
    icon([176, 94, 24, 24], 'E892', '$text', { onClick: media('previous') }), icon([238, 92, 28, 28], '{media.playing:E769/E768|E768}', '$text', { onClick: media('playPause') }), icon([304, 94, 24, 24], 'E893', '$text', { onClick: media('next') })]],
  ['turntable', 'Turntable', 'media', 'The cover spins while music plays.', [240, 290], [
    image([0, 0, 240, 240], 'builtin:image/vinyl', 120, { shadow: { color: '#00000066', blur: 26, y: 10 } }), image([72, 72, 96, 96], '{media.art|builtin:image/vinyl}', 48, moving('spin', 8)), disc([115, 115, 10, 10], '$bg'),
    center([0, 246, 240, 24], '{media.title|Silence}', [TEXT, 17, 600]), center([0, 268, 240, 20], '{media.artist| }', [TEXT, 13, 400])]],
  ['mini-player', 'Mini Player', 'media', 'A small pill that stays out of the way.', [320, 56], [
    pill([0, 0, 320, 56], glass()), image([8, 8, 40, 40], '{media.art|builtin:image/vinyl}', 20), text([60, 6, 168, 24], '{media.title|Nothing playing}', [TEXT, 14, 600]), text([60, 28, 168, 20], '{media.artist| }', [TEXT, 12, 400], '$muted'),
    icon([242, 18, 20, 20], '{media.playing:E769/E768|E768}', '$text', { onClick: media('playPause') }), icon([278, 18, 20, 20], 'E893', '$text', { onClick: media('next') })]],
  ['sound-bars', 'Sound Bars', 'media', 'Dances to whatever you play.', [420, 120], [music([0, 0, 420, 120], 'bars', 36, linear(0, '$accent', '$accent2'))]],
  ['sound-ring', 'Sound Ring', 'media', 'A clock wearing its music.', [260, 260], [music([0, 0, 260, 260], 'ring', 72, both), center([60, 96, 140, 48], '{time:HH:mm}', [DISPLAY, 40, 600]), center([60, 142, 140, 22], '{media.title:cut18}', [TEXT, 12, 500])]],
  ['volume', 'Volume', 'media', 'Loudness as a dial.', [150, 160], [
    card(150, 160), gauge([20, 16, 110, 110], '{volume}', 'arc', both, 10), center([20, 44, 110, 48], '{volume:0|--}', [DISPLAY, 32, 600]), center([20, 122, 110, 22], '{muted:Muted/Volume}', [TEXT, 13, 500], '$muted')]],

  // ---- weather and sky -------------------------------------------------------
  ['weather', 'Weather', 'weather', 'What to wear today.', [280, 160], [
    card(280, 160), text([24, 18, 150, 72], '{weather.temp:0|--}°', [DISPLAY, 62, 300]), right([176, 18, 80, 70], '{weather.icon|⛅}', ['Segoe UI Emoji', 46]),
    text([24, 92, 232, 26], '{weather.text|Waiting for weather}', [TEXT, 17, 600]), text([24, 118, 232, 22], '{weather.city|Your city}  ↑{weather.high:0|--}°  ↓{weather.low:0|--}°', [TEXT, 13, 400], '$muted')]],
  ['forecast', 'Five Days', 'weather', 'The week ahead in one strip.', [400, 130], [
    card(400, 130), ...[1, 2, 3, 4, 5].flatMap((d, i) => [center([16 + i * 74, 14, 72, 22], `{weather.day${d}.date:ddd|--}`, [TEXT, 13, 600], '$muted'), center([16 + i * 74, 36, 72, 40], `{weather.day${d}.icon|⛅}`, ['Segoe UI Emoji', 28]),
      center([16 + i * 74, 78, 72, 22], `{weather.day${d}.high:0|--}°`, [TEXT, 16, 600]), center([16 + i * 74, 98, 72, 20], `{weather.day${d}.low:0|--}°`, [TEXT, 13, 400], '$muted')])]],
  ['moon', 'Moon', 'weather', 'Tonight’s moon.', [170, 170], [
    center([0, 0, 170, 116], '{moon.icon}', ['Segoe UI Emoji', 84], '$text', moving('float', 7, 4)), center([0, 116, 170, 26], '{moon.name}', [TEXT, 16, 600]), center([0, 142, 170, 22], '{moon.percent:0}% lit', [TEXT, 13, 400])]],

  // ---- fun and decoration ------------------------------------------------------
  ['desk-cat', 'Desk Cat', 'fun', 'Naps on your desktop. Does not shed.', [150, 120], [pet([0, 0, 150, 120], 'cat')]],
  ['pond-duck', 'Pond Duck', 'fun', 'A duck with a little pond.', [200, 140], [disc([10, 92, 180, 44], linear(180, '$accent2', '$accent'), { opacity: 0.55 }), pet([45, 0, 110, 116], 'duck', 0.8)]],
  ['slime', 'Slime', 'fun', 'Bounces when it feels like it.', [120, 100], [pet([0, 0, 120, 100], 'slime')]],
  ['photo-frame', 'Photo Frame', 'decor', 'Swap in a picture you love.', [260, 220], [
    shape([0, 0, 260, 220], '#FBFAF6', 4, { shadow: { color: '#00000055', blur: 24, y: 10 } }), image([14, 14, 232, 162], 'builtin:image/dunes', 2), center([14, 180, 232, 32], 'Somewhere warm', ['Segoe Print', 16], '#4A463C')], { rotation: 2 }],
];

for (const [id, name, category, description, size, layers, more = {}] of LIST) {
  save('widgets', id, { id, name, category, description, widget: { id, name, width: size[0], height: size[1], anchor: 'topLeft', x: 40, y: 40, ...more, layers } });
}
console.log(`${LIST.length} widgets`);
