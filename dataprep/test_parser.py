import unittest
import re
import pdb
import itertools
from dataprep.parser import (
    alias_parser,
    qualified,
    examples,
    esp_parens,
    composite_parser,
)

from parsec import ParseError


class TestParser(unittest.TestCase):
    def setUp(self):
        pass

    def test_atomic_parsers(self):
        test_cases = [
            (composite_parser(), [("APPLES", {"primary": "APPLES",},),],),
            (
                alias_parser,
                [
                    (
                        "APPLES (and APPLE CIDER, APPLE JUICE and/or APPLESAUCE)",
                        {
                            "primary": "APPLES",
                            "aliases": ["APPLE CIDER", "APPLE JUICE", "APPLESAUCE",],
                        },
                    ),
                ],
            ),
            (
                qualified,
                [
                    (
                        "pepper, black",
                        {"aliases": ["pepper"], "primary": "pepper, black"},
                    ),
                ],
            ),
            (esp_parens, [("pumpkin (esp. amber or dark)", {"primary": "pumpkin"},),],),
            (
                examples,
                [
                    (
                        "chiles, e.g., habanero, jalapeño",
                        {"primary": "chiles", "aliases": ["habanero", "jalapeño"]},
                    ),
                    (
                        "squash, winter, e.g., butternut",
                        {"primary": "squash, winter", "aliases": ["butternut"]},
                    ),
                ],
            ),
        ]
        for i, parser_cases in enumerate(test_cases):
            parser = parser_cases[0]
            cases = parser_cases[1]
            for i, tc in enumerate(cases):

                if len(tc) > 2:
                    skip = tc[2]
                    if skip:
                        continue

                eg, expected = tc[0], tc[1]
                try:
                    got = parser.parse(eg)
                except ParseError as err:
                    loc = err.loc()
                    m = re.match("(\d+):(\d+)", loc)
                    (s, e) = m.groups()
                    print(f"`{eg[int(s) : int(e)]}`")
                    raise
                else:
                    pass
                finally:
                    pass
                del got["_p"]  # the debug name of parser which matched
                self.assertEqual(expected, got, tc)


if __name__ == "__main__":
    unittest.main()

