// The table of contents of the documentation, for the AI assistants (llmstxt.org).
import type { APIRoute } from 'astro';
import { REPO, SITE } from '../lib/launch.mjs';
import { markdownUrl, pages } from '../lib/markdown';

export const GET: APIRoute = async () => {
	const lines = (await pages()).map(({ id, data }) => `- [${data.title}](${SITE}${markdownUrl(id)}): ${data.description}`);
	const text = `# Thula

> Thula is a free and open source voice dictation application for Linux (Omarchy, and Ubuntu, Debian or Arch Linux with GNOME), Windows and macOS. You hold a key, you talk, you let go: the text is written where your cursor is. The user chooses the engine: a model on their computer, or an online service with their own key. No account, no tracking.

Everything in one file: ${SITE}/llms-full.txt

## Documentation

${lines.join('\n')}

## Optional

- [Source code](${REPO})
`;
	return new Response(text, { headers: { 'Content-Type': 'text/plain; charset=utf-8' } });
};
