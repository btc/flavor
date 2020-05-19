
import Foundation

public struct ListViewModel {
    public internal(set) var name: String
    public internal(set) var id: Int64
    public internal(set) var entries: Dictionary<Int64, (SQL.Entries.State, Date)>
}
