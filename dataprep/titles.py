import re

from . import ingredient_pb2
from . import processor


class TitleProcessor(processor.Processor):
    def run(self, gs):
        for g in gs:
            self.enrich_proto(g, g.proto)

    def enrich_proto(self, g, proto: ingredient_pb2.Ingredient):
        proto.title_normalized = title_norm(proto.title_original)


def title_norm(title):
    m = re.match("([^\(]+) \(", title)
    if m is not None:
        title = m.group(1)

    m = re.match("(.+)—IN GENERAL", title)
    if m is not None:
        title = m.group(1)

    title = title.lower()
    return title
