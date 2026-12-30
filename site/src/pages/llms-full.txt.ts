// The whole documentation in one file, for the AI assistants.
import type { APIRoute } from 'astro';
import { pageMarkdown, pages } from '../lib/markdown';

export const GET: APIRoute = async () => {
	const text = ['# Thula, the complete documentation\n', ...(await pages()).map(pageMarkdown)].join('\n---\n\n');
	return new Response(text, { headers: { 'Content-Type': 'text/plain; charset=utf-8' } });
};
