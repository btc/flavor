

internal func titleComparator(a: GID, b: GID) -> Bool {
    normalizedTitle(of: a) < normalizedTitle(of: b)
}

internal func normalizedTitle(of gid: GID) -> String {
    Protos.titles[gid]!
}
