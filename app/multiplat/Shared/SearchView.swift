import SwiftUI
import KitchenCommon


// construct a list so that when state changes
// the value is read
// and store.findIngredients is called
// returning a list
// which is made into a List view
// no need to make the result also a SwiftUI binding/state/whatever
// ok. let's proceed.
// make a List
// populate with fake data
// then wire up
// store.search(query)
// NB: it must be placed in some execution context
// by execution context i mean

struct SearchView: View {
    @EnvironmentObject private var store: Store
    
    @State private var query = ""
    @State private var searchSelection: [Ingredient] = testIngredients()
    @State private var results: [Ingredient] = testIngredients()
    @State var inPresentationMode = true
    
    var body: some View {
        VStack(alignment: .leading) {
            
            SearchBar(text: $query)
            
            SearchQueryTokensView(tokens: $searchSelection)
                .padding(.horizontal, 10)
                .padding(.top, 6)
            
            Divider()
            
            resultsList
        }
    }
    
    var resultsList: some View {
        ZStack(alignment: .bottomTrailing) {
            
            List {
                ForEach(results, id: \.id) { g in
                    Button(g.titleNormalized) {
                        didTapIngredientRowEntry(g)
                    }
                    .font(inPresentationMode ? .largeTitle : .none)
                    .onLongPressGesture {
                        presentDetailView(g)
                    }
                }
            }
            
            Button(action: {
                inPresentationMode.toggle()
            }, label: {
                Image(systemName: "textformat.size")
                    .font(.title)
                    .foregroundColor(inPresentationMode ? .white : .gray)
                    .padding(3)
                    .background(inPresentationMode ? Color.blue.opacity(0.7) : Color.clear)
            })
            .padding()
        }
    }

    func didTapIngredientRowEntry(_ g: Ingredient) {
        if !searchSelection.contains(g) {
            withAnimation {
                searchSelection.append(g)
                // NB(btc): perf ought not be a concern for the expected, modest array sizes
                searchSelection.sort { $0.titleNormalized < $1.titleNormalized }
            }
        }
    }

    func presentDetailView(_ g: Ingredient) {
        // present the detail view for the ingredient
    }
}



struct SearchView_Previews: PreviewProvider {
    static var previews: some View {
        SearchView(inPresentationMode: false)
        SearchView(inPresentationMode: true)
    }
}
