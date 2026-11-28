# Niron website

English is primary at /Niron/; Russian at /Niron/ru/. Static HTML and CSS, no analytics, accounts, external scripts or backend. Responsive layout and local scrolling for code blocks. The logo is stored locally.

GitHub Pages is enabled with GitHub Actions as the selected source. Pushes affecting site files trigger the "Niron website" workflow; it can also be started manually. Intended public URL: https://luwnfm.github.io/Niron/

Local preview: python3 -m http.server 8000 --directory site. Open http://localhost:8000. The workflow validates internal links, metadata and sitemap, then tests layout at four viewport sizes before deployment. Search Console, Bing and independent archiving are deferred by the founder. Submit the sitemap only after the actual site is live. Project Pages does not control robots.txt at the root of luwnfm.github.io.

Site code: GPL-3.0-only; original technical prose: CC BY 4.0; logo: separate brand policy. See ../LICENSING.md.

## Русский

Основная страница на английском, русская — /ru/. Сайт без аналитики и регистрации. GitHub Pages включён с источником GitHub Actions. Изменения сайта запускают workflow Niron website; его также можно запустить вручную. Регистрации в сторонних сервисах отложены.
