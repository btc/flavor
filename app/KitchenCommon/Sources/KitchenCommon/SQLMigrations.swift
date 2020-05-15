
import Foundation
import SQLiteMigrationManager
import SQLite

struct MigrateInventoryEtc: Migration {
    var version: Int64 = 2
    let db: DB

    init(db: DB) {
        self.db = db
    }

    func migrateDatabase(_ db: Connection) throws {
        let lid = try self.db.createList(named: "Inventory")

        guard lid == DB.idOfInventoryList else {
            fatalError("inventory creation failure: got id \(lid) but expected \(DB.idOfInventoryList)")
        }
    }
}
