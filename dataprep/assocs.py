from typing import List
import re

from . import ingredient
from . import ingredient_pb2
from . import processor
from . import parser

from parsec import ParseError
from parsel import Selector

# if g.title contains (aka .*) or (see also .*) as in
#
# RADISHES—IN GENERAL (see also DAIKON)
# SESAME SEEDS—IN GENERAL (aka GOMA)
# SQUASH, WINTER—IN GENERAL, OR MIXED SQUASHES (see also PUMPKIN; SQUASH, ACORN; SQUASH, BUTTERCUP; SQUASH, BUTTERNUT; SQUASH, DELICATA; SQUASH, HUBBARD; SQUASH, KABOCHA)
#
# then treat GOMA as an alternative title for the purpose of linking assocs
# so the assoc title extractor should return a list of tokens for indexing


class AssocProcessor(processor.Processor):
    def __init__(self, debugger=None):
        self.debug = True
        self.debugger = debugger

        self._tokens_to_id = {}
        self._id_to_title_norm = {}

    def run(self, gs: List[ingredient.Wrapper]):

        self._setup_lookups(gs)

        for g in gs:
            self.process_ingredient(g)

    def process_ingredient(self, g):
        for html in assoc_htmls(g.sel):
            txt = assoc_htmlstr_to_assoc_text(html)
            if is_affinity(txt):
                self.process_affinity(txt)
            else:
                self.process_assoc(g, txt)

    def process_affinity(self, txt):

        self.debugger.did_visit_affinity(txt)

    def process_assoc(self, g: ingredient.Wrapper, txt: str):

        self.debugger.did_visit_assoc(txt)

        # try basic lookup
        tokens = [txt.lower()]
        try:
            got = parser.composite_parser().parse(txt)
            tokens.append(got["primary"].lower())
            for t in got.get("aliases", []):
                tokens.append(t.lower())

        except ParseError as e:
            pass

        linked = []
        for token in tokens:
            if token in self._tokens_to_id:
                gid = self._tokens_to_id[token]
                g.proto.assocs_ids.append(gid)

                self.debugger.did_link_assoc(gid, txt)

        try:
            got = parser.composite_parser().parse(txt)
        except ParseError as e:
            if self.debug:
                self.debug = False
                print()
                print("uncaught:", f"`{txt}`")
                print()
            else:
                pass

    def _setup_lookups(self, gs):

        # TODO
        #
        # for ingredient with title:
        # APPLES (and APPLE CIDER, APPLE JUICE and/or APPLESAUCE)
        # index tokens: apples, apple cider, apple juice, applesauce to GID
        # TODO check that token doesn't already exist (would be a sign of collision)

        for g in gs:

            try:
                data = parser.composite_parser().parse(g.title_original)
                primary = data["primary"].lower()
                self._tokens_to_id[primary] = g.id
                for token in data.get("aliases", []):
                    self._tokens_to_id[token.lower()] = g.id
            except ParseError:
                pass

            # TODO dont depend on title_normalized
            self._id_to_title_norm[g.id] = g.title_normalized

            # TODO dont depend on title_normalized
            tokens = [g.title_normalized]
            for token in tokens:
                self._tokens_to_id[token] = g.id

        for g in gs:
            gid = g.id
            token = g.title_normalized
            self._tokens_to_id[token] = gid
            self._id_to_title_norm[gid] = token


def assoc_htmls(sel):
    return recipe_sel_to_assoc_htmlstrs(sel)


def recipe_sel_to_assoc_htmlstrs(sel):
    return sel.css(".ingredient").extract()


class RegexAbstract(object):
    def __init__(self):
        self.pattern = re.compile("TODO")

    def preprocess_line(self, line):
        return line

    def process_match(self, raw_match):
        return raw_match

    def findall(self, line):
        return self.pattern.findall(line)

    def execute(self, raw_line):
        ret = []
        preprocessed_line = self.preprocess_line(raw_line)
        matches = self.findall(preprocessed_line)
        for raw_m in matches:
            ret.append(self.process_match(raw_m))
        return ret


patterns_to_remove: List[str] = ["<em>", "</em>", "<strong>", "</strong>"]
chars_to_strip: str = " *"


def assoc_htmlstr_to_assoc_text(html):
    for p in patterns_to_remove:
        html = html.replace(p, "")
    sel = Selector(html)
    ret = sel.css(".ingredient *::text").get()
    return ret.strip(chars_to_strip)


def is_affinity(s):
    # TODO this isn't airtight but is yielding decent results for the moment,
    return "+" in s and not s.startswith("“")
