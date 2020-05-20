from typing import List
import re
import networkx as nx

from . import ingredient
from . import search
from . import ingredient_pb2

from parsel import Selector


class AssocProcessor:
    def __init__(self):
        self.search_index = search.SearchIndex()
        self.title_norm_to_id = {}
        pass
        self.G = nx.Graph()

    def enrich_container(self, container: ingredient_pb2.TransferContainer):
        for ids in self.cliques:
            proto_clique = container.cliques.add()
            proto_clique.ids.extend(ids)

    def run(self, gs: List[ingredient.Wrapper]):

        self.search_index.index(gs)

        self.G.add_nodes_from([g.id for g in gs])

        for g in gs:
            self.title_norm_to_id[g.title_normalized] = g.id
        for g in gs:
            self.process_ingredient(g)
        for g in gs:
            u = g.id
            for v in g.proto.assocs_ids:
                self.G.add_edge(u, v)

        self.cliques = list(nx.find_cliques(self.G))
        for g in gs:
            self.enrich_proto(g, g.proto)

    def process_ingredient(self, g):
        for html in assoc_htmls(g.sel):
            self.process_assoc(g, html)

    def process_assoc(self, g: ingredient.Wrapper, html: str):

        # try basic lookup
        txt = assoc_htmlstr_to_assoc_text(html)
        if txt in self.title_norm_to_id:
            gid = self.title_norm_to_id[txt]
            g.proto.assocs_ids.append(gid)

    def enrich_proto(self, g, proto: ingredient_pb2.Ingredient) -> None:
        proto.assocs_ids.extend([])  # TODO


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


patterns_to_remove: List[str] = ["<em>", "</em>"]


def assoc_htmlstr_to_assoc_text(html):
    for p in patterns_to_remove:
        html = html.replace(p, "")
    sel = Selector(html)
    return sel.css(".ingredient *::text").get()

