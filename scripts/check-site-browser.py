"""Responsive layout and language navigation smoke checks."""
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright

root = Path(sys.argv[1] if len(sys.argv) > 1 else "site").resolve()
with sync_playwright() as pw:
    browser = pw.chromium.launch()
    for width in (320, 390, 768, 1280):
        for path, lang in (("index.html", "ru"), ("ru/index.html", "en")):
            page = browser.new_page(viewport={"width": width, "height": 900})
            errors = []
            page.on("pageerror", lambda error: errors.append(str(error)))
            page.goto((root / path).as_uri())
            page.locator("h1").wait_for()
            dims = page.evaluate("() => [document.documentElement.scrollWidth, document.documentElement.clientWidth]")
            assert dims[0] <= dims[1] + 1, (path, width, dims)
            assert page.locator(".hero-code").is_visible()
            assert page.locator("a.primary").first.is_visible()
            page.locator(".language-switch a").first.click()
            assert page.locator("html").get_attribute("lang") == lang
            assert not errors, errors
            page.close()
    browser.close()
print("PASS: both languages at 320, 390, 768, 1280px; no page-level horizontal overflow")
