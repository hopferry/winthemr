/// <reference types="svelte" />
/// <reference types="vite/client" />
/** True in plain-browser builds, where the pretend backend is used. */
declare const __MOCK__: boolean;
declare module 'virtual:apps' { const apps: [role: string, names: string[]][]; export default apps; export const ROLES: string[]; export const STAND_INS: Record<string, string>; }
