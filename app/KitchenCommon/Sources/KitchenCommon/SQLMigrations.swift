
import Foundation
import SQLiteMigrationManager
import SQLite

struct NextMigration: Migration {
    var version: Int64 = 3
    let db: SQL

    init(db: SQL) {
        self.db = db
    }

    func migrateDatabase(_ db: Connection) throws {

    }
}
