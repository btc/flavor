import unittest
import pdb
import itertools
from dataprep.titles import title_norm


class TestTitles(unittest.TestCase):
    def setUp(self):
        pass

    def test_title_norm_handles_in_general(self):
        eg = "GINGER—IN GENERAL (parens)"
        expected = "ginger"
        got = title_norm(eg)
        self.assertTrue("—IN GENERAL" in eg)
        self.assertEqual(expected, got, eg)


if __name__ == "__main__":
    unittest.main()
