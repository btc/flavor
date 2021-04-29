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
    @State private var results: MatrixStore.Result = MatrixStore.Result()

    // list of completions for the query
    @State private var completions: [Ingredient] = []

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

    @State private var showingSheet = false


    var body: some View {
        VStack(alignment: .leading) {

            #if os(macOS)
            // cancel button isnt present on macOS
            SearchBar("Search...", text: $query, isEditing: $isEditing)
            #else
            SearchBar("Search...", text: $query, isEditing: $isEditing)
                .showsCancelButton(isEditing)
                .matchedGeometryEffect(id: searchNamespace,
                                       in: searchNamespace ?? defaultNamespace)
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
                // TODO need to pass in something to this view
                TagCloudView(tokens: $searchSelection)
                    .padding(.horizontal, 10)

                if !searchSelection.isEmpty {
                    Button(systemImage: .arrowRightCircleFill) {
                        showingSheet.toggle()
                    }
                    .padding()
                    .sheet(isPresented: $showingSheet) {
                        IngredientListDetailView(ingredients: searchSelection)
                    }
                }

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
                    results = MatrixStore.Result()
                    return
                }
                results = store.matrix.pairings(value.map { $0.id })
            }
        }
    }

    var resultsList: some View {

        // TODO show something helpful when there are no suggestions.

        ZStack(alignment: .bottomTrailing) {
            VStack(alignment: .leading) {
                List {
                    if searchSelection.isEmpty {
                        Section(header: "all \(Store.protos.ingredients.count) ingredients") {
                            ForEach(Store.protos.ingredients, id: \.id) { g in
                                ingredientRow(g)
                            }
                        }
                    } else {
                        ForEach(results.ranks) { rank in
                            Section(header: headerText(for: rank)) {
                                ForEach(store.matrix.ingredients(rank.ids), id: \.id) { g in
                                    ingredientRow(g)
                                }
                            }
                        }
                    }
                }
                .listStyle(GroupedListStyle())
            }
        }
        .sheet(isPresented: sheetIsPresented,
               onDismiss: {
                subjectOfDetails = nil
               }) {
            subjectOfDetails.map { DetailsSheet(ingredient: $0) }
        }
    }

    func headerText(for rank: MatrixStore.Result.Rank) -> String {
        if rank.isPerfect() {
            return "\(rank.ids.count) perfect pairings"
        }
        return "\(rank.matched) of \(rank.queryCount)"
    }

    func ingredientRow(_ g: Ingredient) -> some View {
        // NB: HStack and Spacer make the full row tappable
        HStack {
            Text(g.titleNormalized)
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
        SearchView(isEditing: false)
    }
}
