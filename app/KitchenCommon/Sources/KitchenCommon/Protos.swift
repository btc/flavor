
// NB: aliases for protos as advised by the swift-protobuf API documentation
// on handling package prefixes
// https://github.com/apple/swift-protobuf/blob/main/Documentation/API.md#generated-struct-name

public typealias TransferContainer = Flavordb_TransferContainer

public struct Ingredient {

    public let id: GID
    public let titleNormalized: String
    public let titleOriginal: String

    public init(id: GID, titleNormalized: String, titleOriginal: String) {
        self.id = id
        self.titleNormalized = titleNormalized
        self.titleOriginal = titleOriginal
    }
}

extension Ingredient: Hashable {
    public func hash(into hasher: inout Hasher) {
        hasher.combine(id)
    }
}

internal func titleComparator(a: GID, b: GID) -> Bool {
    normalizedTitle(of: a) < normalizedTitle(of: b)
}

internal func normalizedTitle(of gid: GID) -> String {
    Protos.titles[gid]!
    Protos.
}
