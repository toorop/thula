// Writes the tables of the page "The best model for your language" from the catalog of the application,
// between their marks. Runs before `dev` and `build`. The rest of the page is written by hand.
import { readFileSync, writeFileSync } from 'node:fs';

const core = (path) => readFileSync(new URL(`../../crates/thula-core/${path}`, import.meta.url), 'utf8');
const PAGE = new URL('../src/content/docs/docs/engines/by-language.md', import.meta.url);

const catalog = JSON.parse(core('catalog/handy.json'));
// The names that the application shows, so that one finds the language there.
const names = new Map([...core('src/languages.rs').matchAll(/\("([a-z]+)", "(.+?)"\)/g)].map(([, code, name]) => [code, name]));
// The three that the application suggests first.
const suggested = new Set([...core('src/catalog.rs').match(/SUGGESTED[^=]*= \[([^]*?)\n\];/)[1].matchAll(/\(\s*"(.+?)"/g)].map(([, id]) => id));
const plain = (code) => ({ nb: 'no', jw: 'jv', tl: 'fil' })[code.split('-')[0]] ?? code.split('-')[0];
// No spaces between their words, or not always: Handy's team counts the characters there.
const CHARACTERS = new Set(['zh', 'yue', 'ja', 'ko', 'th', 'km', 'lo', 'my']);

const byLanguage = new Map();
for (const model of catalog.models) {
	const { accuracy = {}, performance = {} } = catalog.results[model.id] ?? {};
	if (model.role !== 'asr' || model.license.includes('-nc')) continue;
	const spoken = new Set(model.languages.map(plain));
	for (const [code, { error }] of Object.entries(accuracy)) {
		if (!spoken.has(plain(code))) continue;
		const list = byLanguage.get(plain(code)) ?? byLanguage.set(plain(code), []).get(plain(code));
		list.push({ name: model.name, suggested: suggested.has(model.id), size: model.files[model.quant].size / 1e6, speed: performance.cpu ?? 0, error });
	}
}

// One mistake more or less is no difference: then, one that Thula suggests, or else the first in this order.
const pick = (models, order) => {
	const least = Math.min(...models.map(({ error }) => error));
	return models.filter(({ error }) => error <= least + 1).sort((a, b) => b.suggested - a.suggested || a[order] - b[order])[0];
};
const rows = [...byLanguage].map(([code, models]) => {
	// What the page says: under 3 GB with a graphics card; under 1.5 GB and five times faster than the voice without one.
	const best = pick(models.filter(({ size }) => size < 3000), 'error');
	const small = pick(models.filter(({ size, speed, error }) => size < 1500 && speed >= 5 && error < 20), 'size');
	return { language: names.get(code) ?? code, characters: CHARACTERS.has(code), best, small };
});
rows.sort((a, b) => a.language.localeCompare(b.language));

const count = ({ error }) => Math.max(1, Math.round(error));
const table = (rows) => [
	'| Language | With a graphics card | Mistakes | Without one | Mistakes |',
	'|---|---|---|---|---|',
	...rows.map(({ language, characters, best, small }) =>
		`| **${language}**${characters ? '&nbsp;\\*' : ''} | ${best.name} | ${count(best)} | ${small ? `${small.name === best.name ? 'The same' : small.name} | ${count(small)}` : 'None is good enough |'} |`),
].join('\n');

const good = rows.filter(({ best }) => best.error < 10);
const harder = rows.filter(({ best }) => best.error >= 10 && best.error < 20);
const none = rows.filter(({ best }) => best.error >= 20);
const size = (mb) => (mb < 1000 ? `${Math.round(mb)} MB` : `${(mb / 1000).toFixed(1)} GB`);
const used = new Map([...good, ...harder].flatMap(({ best, small }) => [best, small]).filter(Boolean).map((model) => [model.name, model]));
const models = [
	'| Model | Size | Without a graphics card |',
	'|---|---|---|',
	...[...used.values()].sort((a, b) => a.size - b.size).map(({ name, size: mb, speed }) =>
		`| ${name} | ${size(mb)} | ${speed < 2 ? 'Too slow' : `${Math.round(speed)} times faster than your voice`} |`),
].join('\n');

let page = readFileSync(PAGE, 'utf8');
const put = (mark, text) => {
	const block = new RegExp(`(<!-- ${mark} -->)[^]*?(<!-- / -->)`);
	if (!block.test(page)) throw new Error(`by-language.md has no mark "${mark}"`);
	page = page.replace(block, (_, start, end) => `${start}\n\n${text}\n\n${end}`);
};
put('good', table(good));
put('harder', table(harder));
put('none', `${none.map(({ language }) => language).join(', ')}.`);
put('models', models);
// These numbers are also in the sentences.
for (const said of [`${rows.length} languages`, `${none.length} languages`]) if (!page.includes(said)) throw new Error(`by-language.md should say "${said}"`);
if (page !== readFileSync(PAGE, 'utf8')) writeFileSync(PAGE, page);
