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
            MyStuffView()
                .tabItem {
                    if selected == 3 {
                        Image(systemName: Config.myStuffSymbolFill)
                    } else {
                        Image(systemName: Config.myStuffSymbol)
                    }
                    Text("My Stuff")
                }
                .tag(3)
        }
        .onChange(of: selected) { _ in
            ChatContextStore.shared.activeContext = .general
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
