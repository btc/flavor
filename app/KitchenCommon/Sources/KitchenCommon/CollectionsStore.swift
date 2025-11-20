import Foundation

public class CollectionsStore {

    private let sql: SQL
    // TODO maybe combine is preferable
    private var mostRecentlySaved: PID?
    private var mostRecentsIds: Set<GID>?

    init(sql: SQL) {
        self.sql = sql
    }
    
    public func isNovel(selection: [GID], completion: @escaping (Bool) -> Void) {
        self.retrievePairings { (pairings: [SQL.PairingData]) in
            let ingredientSet = Set(selection)
            
            for existingPairing in pairings {
                if Set(existingPairing.ingredientIDs) == ingredientSet {
                    completion(false)
                    return
                }
            }
            completion(true)
        }
    }

    public func savePairing(_ ids: [GID], _ completion: ((Bool) -> Void)?  = nil) {
        
        isNovel(selection: ids) { [weak self] isNovel in
            guard let self = self, isNovel else {
                completion?(false) 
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
    
    public func retrievePairings(_ completion: @escaping ([SQL.PairingData]) -> Void) {
        DispatchQueue.global(qos: .userInitiated).async {
            do {
                let pairings = try self.sql.retrievePairings()
                DispatchQueue.main.async {
                    print("Retrieved pairings:", pairings)
                    completion(pairings)
                }
            } catch {
                DispatchQueue.main.async {
                    print("Error retrieving pairings:", error)
                    completion([])
                }
            }
        }
    }
}
