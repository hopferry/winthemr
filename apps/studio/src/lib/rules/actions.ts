import type { Action, Theme, Widget } from '$lib/model';

export const MEDIA = [['playPause', 'Play or pause'], ['next', 'Next song'], ['previous', 'Previous song'], ['mute', 'Mute'], ['volumeUp', 'Louder'], ['volumeDown', 'Quieter']] as const;
export const SYSTEM = [['startMenu', 'Open Start'], ['search', 'Open Search'], ['showDesktop', 'Show the desktop'], ['taskView', 'Task view'], ['settings', 'Windows Settings'], ['lock', 'Lock the PC'], ['studio', 'Open WinThemr'], ['nextLayout', 'Next window layout'], ['nextWindow', 'Go to the next window'], ['previousWindow', 'Go to the window before'], ['swapWindow', 'Swap with the next window'], ['makeMain', 'Make this the main window'], ['freeWindow', 'Let this window float, or not'], ['widerMain', 'Bigger main window'], ['narrowerMain', 'Smaller main window']] as const;

const small = (s: string | undefined) => (s ? s[0].toLowerCase() + s.slice(1) : '');
/** What an action does, in words that fit after "do" or "then". */
export function sayAction(a: Action, known: { themes: Theme[]; widgets: Widget[] } = { themes: [], widgets: [] }): string {
  switch (a.type) {
    case 'none': return '';
    case 'open': return a.target ? `open ${a.target.replace(/^https?:\/\/(www\.)?|\/$/g, '').replace(/^.*[\\/](?=[^\\/]+\.exe$)|\.exe$/gi, '')}` : '';
    case 'media': return small(MEDIA.find(([id]) => id === a.command)?.[1]);
    case 'system': return small(SYSTEM.find(([id]) => id === a.command)?.[1]);
    case 'applyTheme': return `switch to ${known.themes.find((t) => t.meta.id === a.id)?.meta.name ?? 'another theme'}`;
    case 'toggleWidget': return `show or hide ${known.widgets.find((w) => w.id === a.id)?.name ?? 'a widget'}`;
    default: return '';
  }
}
