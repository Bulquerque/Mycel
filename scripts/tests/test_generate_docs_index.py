import unittest

from scripts import generate_docs_index as index


class DocsIndexTest(unittest.TestCase):
    def test_reader_sources_in_english_index(self):
        entries = index.collect_entries()
        reader = [entry for entry in entries if entry.category.key == "reader"]
        paths = [entry.path for entry in reader]
        for path in (
            "READER-ROADMAP.en.md", "READER-API.en.md", "READER-ARCHITECTURE.en.md",
            "READER-CORE-API-AUDIT.en.md", "docs/reader/DAODEJING-01.en.md",
        ):
            self.assertEqual(paths.count(path), 1, path)
        self.assertTrue(all(entry.language in {"default", "en"} for entry in reader))
        self.assertNotIn("繁體中文", next(e.summary for e in reader if e.path == "READER-ROADMAP.en.md"))

    def test_blog_and_reader_links_survive_generation(self):
        html = index.render_page(index.collect_entries())
        self.assertIn('href="/Mycel/blog/">Blog</a>', html)
        self.assertIn('href="/Mycel/blog/">Visit Blog</a>', html)
        self.assertEqual(html.count('href="' + index.GITHUB_BLOB_BASE + 'READER-API.en.md"'), 1)
