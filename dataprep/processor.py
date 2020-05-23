from . import ingredient_pb2


class Processor:
    def run(self, gs):
        pass

    def enrich_proto(self, g, proto: ingredient_pb2.Ingredient):
        pass

    def enrich_container(self, container: ingredient_pb2.TransferContainer):
        pass
