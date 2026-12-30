// Makes the page of the changelog from CHANGELOG.md, at the root of the code: it is written once.
// Runs before `dev` and `build`. The page is ignored by git: edit CHANGELOG.md.
import { readFileSync, writeFileSync } from 'node:fs';

const source = readFileSync(new URL('../../CHANGELOG.md', import.meta.url), 'utf8');
// "## [0.9.0] - 2027-01-15 - Title" becomes "## 0.9.0, 2027-01-15", with its title in bold below.
const versions = source
	.slice(source.indexOf('\n## ') + 1)
	.replace(/^## \[Unreleased\]$/m, '## Coming next')
	.replace(/^## \[(.+?)\] - (\d{4}-\d{2}-\d{2})(?: - (.+))?$/gm, (_, version, date, title) => `## ${version}, ${date}${title ? `\n\n**${title}**` : ''}`);

writeFileSync(
	new URL('../src/content/docs/docs/changelog.md', import.meta.url),
	`---
title: Changelog
description: Every version of Thula, the newest first, with what was added, changed and fixed.
tableOfContents:
  maxHeadingLevel: 2
---

<!-- Made from CHANGELOG.md by site/scripts/changelog.mjs: do not edit it here. -->

What changes in Thula for you, the newest version first.

${versions}`,
);
