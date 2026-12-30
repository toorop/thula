// One address, two forms: the page for a browser, and Markdown for an assistant that asks for it
// (`Accept: text/markdown`). Everything else is a plain file.

/** How much a type is wanted, from 0 to 1. @param {string} accept @param {string} type */
export function wanted(accept, type) {
	const entry = accept.toLowerCase().split(',').map((part) => part.trim().split(/\s*;\s*/)).find(([name]) => name === type);
	if (!entry) return 0;
	const q = entry.find((part) => part.startsWith('q='));
	return q ? Number(q.slice(2)) || 0 : 1;
}

export default {
	async fetch(request, env) {
		const url = new URL(request.url);
		const accept = request.headers.get('Accept') ?? '';
		const markdown = wanted(accept, 'text/markdown');
		const page = url.pathname.endsWith('/');

		let response;
		if (page && markdown > 0 && markdown >= wanted(accept, 'text/html')) {
			// The home page is mostly pictures: its Markdown is the list of the documentation.
			const file = url.pathname === '/' ? '/llms.txt' : `${url.pathname.slice(0, -1)}.md`;
			const found = await env.ASSETS.fetch(new Request(new URL(file, url), request));
			if (found.ok || found.status === 304) response = found;
		}
		const isMarkdown = Boolean(response) || url.pathname.endsWith('.md');
		response = new Response((response ??= await env.ASSETS.fetch(request)).body, response);
		response.headers.append('Vary', 'Accept');
		if (isMarkdown && response.ok) {
			response.headers.set('Content-Type', 'text/markdown; charset=utf-8');
			// The page is the original: the search engines show it, and not its copy.
			response.headers.set('Link', `<${url.origin}${url.pathname.replace(/\.md$/, '/')}>; rel="canonical"`);
		}
		return response;
	},
};
