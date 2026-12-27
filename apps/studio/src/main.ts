import { mount } from 'svelte';
import './styles/base.css';
import App from './App.svelte';
import { start } from '$lib/state/app.svelte';

void start().then(() => mount(App, { target: document.getElementById('app')! }));
