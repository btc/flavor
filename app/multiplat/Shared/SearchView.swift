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
    @State var subjectOfDetails: Ingredient? = nil
    var sheetIsPresented: Binding<Bool> {
        Binding(get: {
            subjectOfDetails != nil
        }) { (newVal) in

        }
    }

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

            List(results, id: \.id) { g in
                HStack {
                    Text(g.titleNormalized)
                        .font(inPresentationMode ? .largeTitle : .none)
                        // TODO font bold if presentation mode
                    Spacer()
                }
                .contentShape(Rectangle())
                .onTapGesture {
                    addToSelection(g)
                }
                .onLongPressGesture {
                    subjectOfDetails = g
                }
            }

            presentationModeToggle
                .padding()
        }
        .sheet(isPresented: sheetIsPresented,
               onDismiss: {
                subjectOfDetails = nil
               }) {
            subjectOfDetails.map { DetailsSheet(ingredient: $0) }
        }
    }

    var presentationModeToggle: some View {
        Button(action: {
            inPresentationMode.toggle()
        }, label: {
            Image(systemName: "textformat.size")
                .font(.title)
                .foregroundColor(inPresentationMode ? .white : .gray)
                .padding(5.0)
                .background(inPresentationMode ? Color.blue.opacity(0.6) : Color.clear)
                .cornerRadius(3)
        })
    }

    func addToSelection(_ g: Ingredient) {
        if !searchSelection.contains(g) {
            withAnimation {
                searchSelection.append(g)
                // NB(btc): perf ought not be a concern for the expected, modest array sizes
                searchSelection.sort { $0.titleNormalized < $1.titleNormalized }
            }
        }
    }
}

struct SearchView_Previews: PreviewProvider {
    static var previews: some View {
        SearchView(inPresentationMode: false)
        SearchView(inPresentationMode: true)
    }
}
