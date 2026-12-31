/** Which app is what; made by apps/studio/vite.apps.ts. */
declare module 'virtual:apps' { const apps: [role: string, names: string[]][]; export default apps; export const ROLES: string[]; export const STAND_INS: Record<string, string>; }
