import SwiftUI
import KitchenCommon
import SwiftUIX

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
    @State private var completions: [Ingredient] = []
    @State var inPresentationMode = true
    @State var subjectOfDetails: Ingredient? = nil
    @State var isEditing = false
    
    var sheetIsPresented: Binding<Bool> {
        Binding(get: {
            subjectOfDetails != nil
        }) { _ in }
    }
    
    var body: some View {
        VStack(alignment: .leading) {
            
            SearchBar("Search...", text: $query, isEditing: $isEditing)
                .showsCancelButton(isEditing)
            
            if isEditing {
                Spacer()
                
                List(completions, id: \.id) { g in
                    // TODO fix lack of highlighting
                    HStack {
                        Text(g.titleNormalized)
                        Spacer()
                    }
                    .contentShape(Rectangle())
                    .onTapGesture {
                        addToSelection(g)
                        query = ""
                        isEditing = false
                        UIApplication.shared.endEditing()
                    }
                }
            } else {
                SearchQueryTokensView(tokens: $searchSelection)
                    .padding(.horizontal, 10)
                
                Divider()
                
                resultsList
            }
        }
        .onChange(of: query) { value in
            DispatchQueue.global(qos: .userInteractive).async {
                completions = store.search(value)
            }
        }
        .onChange(of: searchSelection) { value in
            DispatchQueue.global(qos: .userInteractive).async {
                results = store.getIntersection(value.map { $0.id })
            }
        }
    }
    
    var resultsList: some View {
        ZStack(alignment: .bottomTrailing) {
            
            // TODO remove row when selected
            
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
