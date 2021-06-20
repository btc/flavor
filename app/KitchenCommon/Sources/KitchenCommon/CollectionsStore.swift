import Foundation

public class CollectionsStore {

    private let sql: SQL

    // TODO maybe combine is preferable
    private var mostRecentlySaved: PID?
    private var mostRecentsIds: Set<GID>?

    init(sql: SQL) {
        self.sql = sql
    }

    public func isNovel(selection: [GID]) -> Bool {
        mostRecentsIds?.elementsEqual(selection) ?? false
    }

    public func savePairing(_ ids: [GID], _ completion: ((Bool) -> Void)?  = nil) {

        if !isNovel(selection: ids) {
            completion?(true)
            return
        }

        DispatchQueue.global(qos: .userInitiated).async {
            do {

                let pid = try self.sql.savePairing(ids)

                DispatchQueue.main.async {
                    self.mostRecentlySaved = pid
                    self.mostRecentsIds = Set(ids)
                    completion?(true)
                }
            } catch {
                DispatchQueue.main.async {
                    completion?(false)
                }
            }
        }
    }
}
