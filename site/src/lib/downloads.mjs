import { REPO } from './launch.mjs';

/** The last version, whichever it is: packaging/release.sh never changes the names of the files. */
const LATEST = `${REPO}/releases/latest/download`;

/** What to choose from, for each system. `page` tells how to install `file`. */
export const SYSTEMS = [
	{ name: 'Linux', about: 'Ubuntu, Debian, Arch Linux, Omarchy', choices: [
		{ name: 'Ubuntu and Debian', about: 'Ubuntu 26.04 or Debian 13, with GNOME', file: 'thula_amd64.deb', page: '/docs/install-ubuntu/' },
		{ name: 'Arch Linux', about: 'With GNOME', file: 'PKGBUILD', page: '/docs/install-arch/' },
		{ name: 'Omarchy', about: 'Built on your computer: the guide says how', page: '/docs/install-linux/' },
	] },
	{ name: 'Windows', about: 'Any 64-bit Windows', choices: [
		{ name: 'Windows', about: 'Any 64-bit Windows', file: 'Thula-Setup.exe', page: '/docs/install-windows/' },
	] },
	{ name: 'Mac', about: 'With an Apple chip or an Intel processor', choices: [
		{ name: 'Apple chip', about: 'M1 and later', file: 'Thula-aarch64.dmg', page: '/docs/install-mac/' },
		{ name: 'Intel processor', about: 'Older Macs', file: 'Thula-x86_64.dmg', page: '/docs/install-mac/' },
	] },
];

/** The address of each file, by its name. */
export const FILES = Object.fromEntries(SYSTEMS.flatMap(({ choices }) => choices).filter(({ file }) => file).map(({ file }) => [file, `${LATEST}/${file}`]));

/** The page that tells how to install a file also downloads it: a page that is left too early
    would cancel its own download. */
export const link = ({ file, page }) => (file ? `${page}?get=${file}` : page);
