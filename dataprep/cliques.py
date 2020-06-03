from typing import List

from . import ingredient
from . import ingredient_pb2
from . import processor

import networkx as nx


class Processor(processor.Processor):
    def __init__(self, debugger=None):

        self._debugger = debugger
        self.G = nx.Graph()

    def run(self, gs: List[ingredient.Wrapper]):

        self.G.add_nodes_from([g.id for g in gs])
        for g in gs:
            u = g.id
            for v in g.proto.assocs_ids:
                self.G.add_edge(u, v)

        self.cliques = list(nx.find_cliques(self.G))

        self._debugger.did_compute_cliques(self.cliques)

    def enrich_container(self, container: ingredient_pb2.TransferContainer):
        for ids in self.cliques:
            proto_clique = container.cliques.add()
            proto_clique.ids.extend(ids)
