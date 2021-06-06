import Foundation

public func temporaryFilepath() throws -> URL {
    let filename = UUID().uuidString
    return FileManager.default
        .temporaryDirectory.absoluteURL
        .appendingPathComponent(filename)
}

public func makeTempDB(ingredients: [Ingredient] = [Ingredient]()) throws -> (SQL, () -> ()) {
    let db = try SQL.open(path: nil, ingredients: ingredients)
    let closer = {
        db.close()
    }
    return (db, closer)
}

public func makeTempStore() throws -> (Store, () -> ()) {
    let url = try temporaryFilepath()
    let s = try Store(url: url)
    let closer = {
        s.close()
        try! FileManager.default.removeItem(at: url)
    }
    return (s, closer)
}
