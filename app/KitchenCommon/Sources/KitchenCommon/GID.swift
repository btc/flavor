
public typealias GID = Int64

extension Sequence where Iterator.Element == GID {
    func sortByTitleNormalized() -> [GID] {
        self.sorted(by: titleComparator)
    }
}
