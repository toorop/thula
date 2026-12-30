// When a page last changed: the date of the last commit of its file. For the sitemap and schema.org.
import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';

/** @param {string} pathname such as /docs/privacy/ */
export function modified(pathname) {
	const path = pathname.replace(/^\/|\/$/g, '');
	const file = [
		...(path === 'docs/changelog' ? ['../CHANGELOG.md'] : []),
		`src/content/docs/${path}.md`,
		`src/content/docs/${path}/index.md`,
		`src/pages/${path || 'index'}.astro`,
	].find((name) => existsSync(name));
	return (file && execFileSync('git', ['log', '-1', '--format=%cI', '--', file], { encoding: 'utf8' }).trim()) || undefined;
}
