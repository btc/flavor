import unittest
import pdb
import itertools
from dataprep.parser import alias_parser, qualified, examples, esp


class TestAssocs(unittest.TestCase):
    def setUp(self):
        pass

    def test_esp(self):
        eg = "pumpkin (esp. amber or dark)"
        expected = {"primary": "pumpkin"}
        got = esp.parse(eg)
        self.assertEqual(expected, got)

    def test_examples(self):
        eg = "chiles, e.g., habanero, jalapeño"
        expected = {"primary": "chiles", "aliases": ["habanero", "jalapeño"]}
        got = examples.parse(eg)
        self.assertEqual(expected, got)
        with self.assertRaises(Exception):
            examples.parse("beans")

    def test_qualified(self):
        expected = "pepper, black"
        got = qualified.parse(expected)
        self.assertEqual(expected, got["primary"])
        with self.assertRaises(Exception):
            qualified.parse("beans")

    def test_assoc_parser(self):
        test_cases = [()]
        expected = {
            "primary": "APPLES",
            "aliases": ["APPLE CIDER", "APPLE JUICE", "APPLESAUCE",],
        }
        eg = "APPLES (and APPLE CIDER, APPLE JUICE and/or APPLESAUCE)"
        got = alias_parser.parse(eg)
        self.assertEqual(expected, got)


if __name__ == "__main__":
    unittest.main()

