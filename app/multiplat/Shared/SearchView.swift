import SwiftUI
import KitchenCommon
import SwiftUIX

// TODO flash the clock when modifying selection
// TODO SearchHistoryView
// TODO selecting an item in the history view moves the existing selection to history

// TODO extract common data into configs

struct SearchConfig {
    var query: String
    var isEditing: Bool
    var selection: [Ingredient]
    var previousSelections: [[Ingredient]]
    var results: [Ingredient] = []
    var completions: [Ingredient] = []
}

struct DetailsConfig {
    var subjectOfDetails: Ingredient?
    var sheetIsPresented: Bool {
        get {
            subjectOfDetails != nil
        }
    }
}

// SearchView contains a fully-featured ingredient search functionality.
struct SearchView: View {

    // the main data store
    @EnvironmentObject private var store: Store

    // the user's current search query
    @State private var query = ""

    // the set of ingredients currently selected
    @State private var searchSelection: [Ingredient] = []

    // previous search selections used to display history
    @State private var previousSelections: [[Ingredient]] = []

    // the list of search results for the given selection
    @State private var results: [Ingredient] = []

    // list of completions for the query
    @State private var completions: [Ingredient] = []

    // determines whether text is large or small
    @State var inPresentationMode = true

    // the ingredient to show the details of
    @State var subjectOfDetails: Ingredient? = nil

    // determines whether to show false: results <or> true: completions
    @State var isEditing = false

    // for animating the movement from result list to search selection token
    var searchNamespace: Namespace.ID?

    @Namespace private var defaultNamespace

    // determines whether to display the sheet
    var sheetIsPresented: Binding<Bool> {
        Binding(get: { subjectOfDetails != nil }) { _ in }
    }

    var body: some View {
        VStack(alignment: .leading) {

            #if os(macOS)
            // cancel button isnt present on macOS
            SearchBar("Search...", text: $query, isEditing: $isEditing)
            #else
            SearchBar("Search...", text: $query, isEditing: $isEditing)
                .showsCancelButton(isEditing)
                .matchedGeometryEffect(id: searchNamespace, in: searchNamespace ?? defaultNamespace)
            #endif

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

                        #if os(macOS)
                        NSApplication.shared.resignFirstResponder()
                        #else
                        UIApplication.shared.endEditing()
                        #endif
                    }
                }
            } else {
                SearchQueryTokensView(tokens: $searchSelection)
                    .padding(.horizontal, 10)

                // TODO use something else. this looks weird with row dividers
                Divider()

                resultsList
            }
        }
        .onChange(of: query) { value in
            DispatchQueue.global(qos: .userInteractive).async {
                // TODO take filters into consideration when deriving completions
                completions = store.search(value)
            }
        }
        .onChange(of: searchSelection) { value in
            DispatchQueue.global(qos: .userInteractive).async {
                if value.isEmpty {
                    results = Store.protos.ingredients
                    return
                }
                // TODO(btc): this is not the ideal place to de-dupe entries
                // a hack for now
                results = store.getIntersection(value.map { $0.id })
                    .sorted { $0.titleNormalized < $1.titleNormalized }
                    .filter { !value.contains($0) }
            }
        }
    }

    var suggestions: some View {
        HStack {
            if searchSelection.isEmpty {
                Text("\(Store.protos.ingredients.count) ingredients to explore")
            } else {
                switch results.count {
                case 0:
                    VStack {
                        Text("\(searchSelection.count) ingredients selected")
                            .bold()
                        Text("this combination is maximized")

                        Text("you can also try removing an ingredient")
                    }

                    // TODO action: add to collection
                    // TODO action: suggest a removal
                    // TODO action: contribute a new pairing
                case 1:
                    Text("just 1 more suggestion")
                default:
                    Text("\(results.count) suggested pairings")
                }

            }

        }
        .padding(.leading, 10)
    }

    var resultsList: some View {
        ZStack(alignment: .bottomTrailing) {

            VStack(alignment: .leading) {

                suggestions

                List(searchSelection.isEmpty ? Store.protos.ingredients : results, id: \.id) { g in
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

                previousSelections.append(searchSelection)
                searchSelection.append(g)
                // NB(btc): perf ought not be a concern for the expected, modest array sizes
                searchSelection.sort { $0.titleNormalized < $1.titleNormalized }
            
        }
    }
}

struct SearchView_Previews: PreviewProvider {
    static var previews: some View {
        SearchView(inPresentationMode: false, isEditing: false)
        SearchView(inPresentationMode: true)
    }
}
