// The places a picture of an icon pack can go, in people's words.

export interface Place { role: string; name: string }
const places = (list: Record<string, string>): Place[] => Object.entries(list).map(([role, name]) => ({ role, name }));

/** Every role of `iconpack::ROLES`, each in one group. */
export const PLACES: { title: string; hint: string; places: Place[] }[] = [
  { title: 'Taskbar', hint: 'Windows’ own buttons', places: places({ start: 'Start', search: 'Search', taskView: 'Task View', widgets: 'Widgets' }) },
  { title: 'Desktop and folders', hint: '', places: places({ computer: 'This PC', trash: 'Bin', trashFull: 'Full bin', network: 'Network', folder: 'Folder', documents: 'Documents', downloads: 'Downloads' }) },
  {
    title: 'Kinds of apps', hint: 'For every app of that kind, also on a friend’s PC', places: places({
      files: 'Files', browser: 'Browser', mail: 'Mail', music: 'Music', photos: 'Photos', video: 'Video', notes: 'Notes', todo: 'To-do', calendar: 'Calendar', clock: 'Clock', weather: 'Weather', news: 'News', map: 'Maps',
      calculator: 'Calculator', paint: 'Paint', camera: 'Camera', snip: 'Screenshots', recorder: 'Recorder', chat: 'Chat', phone: 'Phone', assistant: 'Assistant', store: 'Store', games: 'Games', cloud: 'Cloud', settings: 'Settings',
      security: 'Security', monitor: 'Task manager', tools: 'System tools', terminal: 'Terminal', code: 'Code', remote: 'Remote', access: 'Accessibility', help: 'Help', other: 'Other apps',
    }),
  },
];
