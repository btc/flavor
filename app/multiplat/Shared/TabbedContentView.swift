import SwiftUI
import KitchenCommon

struct TabbedContentView: View {
    // TODO double tap search to focus the field
    @State private var selected = 1

    var body: some View {
        TabView(selection: $selected) {
            MultiSearchView()
                .tabItem {
                    if selected == 0 {
                        Image(systemName: "magnifyingglass.circle.fill")
                    } else {
                        Image(systemName: "magnifyingglass.circle")
                    }
                    Text("Search")
                }
                .tag(0)
            InventoryView()
                .tabItem {
                    if selected == 3 {
                        Image(systemName: Config.inventorySymbolFill)
                    } else {
                        Image(systemName: Config.inventorySymbol)
                    }
                    Text("My Inventory")
                }
                .tag(3)
        }
    }
}

struct ContentView_Previews: PreviewProvider {

    static var store = try! Store()

    static var previews: some View {
        TabbedContentView()
            .environmentObject(store)
    }
}
