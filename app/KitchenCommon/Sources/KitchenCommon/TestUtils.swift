import Foundation

public func temporaryFilepath() throws -> URL {
    let filename = UUID().uuidString
    return FileManager.default
        .temporaryDirectory.absoluteURL
        .appendingPathComponent(filename)
}

public func makeTempDB(ingredients: [Ingredient] = [Ingredient]()) throws -> (DB, () -> ()) {
    let url = try temporaryFilepath()
    let db = try DB.open(path: url.absoluteString, ingredients: ingredients)
    let closer = {
        db.close()
        try! FileManager.default.removeItem(at: url)

    }
    return (db, closer)
}

public func makeTempStore() throws -> (Store, () -> ()) {
    let url = try temporaryFilepath()
    let s = try Store(db: url)
    let closer = {
        s.close()
        try! FileManager.default.removeItem(at: url)
    }
    return (s, closer)
}
