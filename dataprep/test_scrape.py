import os
from parsel import Selector
import tempfile
import unittest
import pdb
import itertools
from dataprep.scrape import (
    export_protodata,
    is_affinity,
    isnt_affinity,
    DB,
)


class TestStringMethods(unittest.TestCase):
    def setUp(self):
        self.db = DB()

    def test_title_norm(self):
        r = self.db.search("dashi", limit=1)
        self.assertEquals("dashi", r.title_norm)

    @unittest.skip("")
    def test_match_spices(self):
        titles = list(map(lambda x: x.title_norm(), self.ingredients))
        self.assertIn("cumin", titles)
        self.assertIn("sage", titles)
        num_found = len([t for t in titles if t in self.spices])
        self.assertTrue(num_found >= 35)

    def test_cluster(self):
        query = [
            ("chickpeas", 2),
            ("collard", 1),
            ("eggplant", 2),
        ]
        for q in query:
            results = self.db.search(q[0])
            self.assertTrue(len(results) == q[1])

    def test_is_affinity(self):
        self.assertTrue(is_affinity("foo + bar"))
        self.assertFalse(isnt_affinity("foo + bar"))
        self.assertFalse(is_affinity("doobar"))
        self.assertTrue(isnt_affinity("doobar"))

    def test_assocs_affinities_paprika(self):
        r = self.db.search("paprika", 1)
        self.assertEquals(1, len(r.affinities_strings))
        self.assertEquals(50, len(r.assocs_strings))

    def test_discover_num_unique_assocs(self):
        self.assertEquals(7213, len(self.db._unique_assocs))

    @unittest.skip("")
    def test_export_protodata(self):
        fn = tempfile.mktemp()
        export_protodata(fn)
        sz = sizeof_fmt(os.stat(fn).st_size, "\n")
        # print("\n", "size of protodata:", sz, "\n")
        os.remove(fn)

    def test_match_assoc_example(self):
        self.db._match_assocs()

        test_cases = [
            # asserting that A has assoc B
            ("spinach", "thyme"),
            # TODO NB: tangerines cannot be found because it is formatted as “TANGERINES (see ORANGES, MANDARIN)”
            # may need to create aliases so tangerines go to oranges, mandarin etc
            # ("cranberries", "tangerines"),
        ]
        for case in test_cases:
            a, b = case[0], case[1]

            ids = self.db.search(a, 1).assocs_by_id
            other = self.db.search(b, 1).id
            self.assertIn(other, ids)

    def test_match_assocs_to_ingreds(self):
        self.db._match_assocs()
        gs = self.db._debug_ingreds_sorted_by_assoc_completeness()

        num_buckets = 10
        buckets = [0] * (num_buckets + 1)

        for elem in gs:
            g = elem[0]
            pct = elem[1]
            i = int(pct / (100 / num_buckets))
            buckets[i] = buckets[i] + 1

        expected = [9, 12, 18, 92, 246, 178, 64, 13, 2, 0, 2]
        self.assertEquals(expected, buckets)

    @unittest.skip("TODO: fix this function, make it work")
    def test_ingredient_scraping_eg_pates(self):
        html = '<p class="ingredient"><strong><em>pât</em>é<em>s</em></strong></p>'
        sel = Selector(html)
        expected = "pâtés"
        # got = sel.css(".ingredient *::text").getall()
        # xpath = "//*[@class="chapter003k"]/div[1]/div[12]/p[8]"
        got = sel.xpath('string(//p[@class="ingredient"]//text())').getall()
        self.assertEquals(expected, got)

    def test_unmatched_singles(self):
        diagnostic = self.db._match_assocs()

        for s in sorted(diagnostic["unmatched_singles"]):
            if len(s) == 1:
                print(s)
            continue
            for g in self.db.ingredients:
                if g.title_norm.find(s) != -1:
                    print(g.title_norm, s)


def sizeof_fmt(num, suffix="B"):
    for unit in ["", "Ki", "Mi", "Gi", "Ti", "Pi", "Ei", "Zi"]:
        if abs(num) < 1024.0:
            return "%3.1f%s%s" % (num, unit, suffix)
        num /= 1024.0
    return "%.1f%s%s" % (num, "Yi", suffix)


if __name__ == "__main__":
    unittest.main()
