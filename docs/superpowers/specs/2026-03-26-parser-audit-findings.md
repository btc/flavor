# Parser Audit Findings — Full Extraction Review

Comprehensive line-by-line audit of all 29,930 parsed association strings.

## Summary

| Metric | Count | % |
|---|---|---|
| Total lines | 29,930 | 100% |
| Good | 29,662 | 99.1% |
| Suspicious | 217 | 0.7% |
| Bad | 61 | 0.2% |

## Root Causes

### 1. Direct qualified forms don't flip (~150 occurrences)

When the input is `X, Y` (no `e.g.`), the `trailing_simple_qualifier` combinator catches it and discards `Y` as noise. But many of these are legitimate qualified ingredients that should produce both `X, Y` and `Y X`.

This happens because these forms aren't in the external trie (`food_data.rs`), so the `qualified()` combinator rejects them, and the greedy fallback eats the qualifier.

**Fix:** Add the book's own 824 normalized titles to the disambiguation set alongside the trie.

### 2. `general_eg_specifics` generates nonsensical inversions (~100 occurrences)

`desserts, e.g., cakes` → `cakes desserts`. The flip logic assumes sub-variety relationship.

**Impact:** Almost entirely harmless. These names don't match any titles and create no graph edges. Only "winter" and "southwestern" are minor exceptions.

### 3. Bare modifiers extracted as standalone words (~20 occurrences)

When `or` splits a list, the parser extracts bare modifiers: `apricots, dried or fresh` → `fresh` standalone.

### 4. `(u.s.) cuisine` parenthetical strips too much (~10 occurrences)

`southern (u.s.) cuisine` → `southern` (drops "cuisine").

---

## Every Erroneous or Suspicious Extraction

### Category 1: Direct qualified forms — qualifier dropped, no flip

These inputs are `X, Y` where `Y` is a meaningful qualifier. The parser extracts only `X`.

| Input | Got | Should get |
|---|---|---|
| `pepper, black` | `pepper` | `pepper, black \| black pepper` |
| `salt, sea` | `salt` | `salt, sea \| sea salt` |
| `basil, thai` | `basil` | `basil, thai \| thai basil` |
| `mushrooms, portobello` | `mushrooms` | `mushrooms, portobello \| portobello mushrooms` |
| `onions, red` | `onions` | `onions, red \| red onions` |
| `onions, green` | `onions` | `onions, green \| green onions` |
| `sprouts, bean` | `sprouts` | `sprouts, bean \| bean sprouts` |
| `stock, vegetable` | `stock` | `stock, vegetable \| vegetable stock` |
| `olives, black` | `olives` | `olives, black \| black olives` |
| `chocolate, white` | `chocolate` | `chocolate, white \| white chocolate` |
| `chocolate, mexican` | `chocolate` | `chocolate, mexican \| mexican chocolate` |
| `oregano, mexican` | `oregano` | `oregano, mexican \| mexican oregano` |
| `paprika, smoked` | `paprika` | `paprika, smoked \| smoked paprika` |
| `endive, belgian` | `endive` | `endive, belgian \| belgian endive` |
| `mustard, dijon` | `mustard` | `mustard, dijon \| dijon mustard` |
| `miso, white` | `miso` | `miso, white \| white miso` |
| `rice, wild` | `rice` | `rice, wild \| wild rice` |
| `rice, fried` | `rice` | `rice, fried \| fried rice` |
| `milk, coconut` | `milk` | `milk, coconut \| coconut milk` |
| `milk, condensed` | `milk` | `milk, condensed \| condensed milk` |
| `milk, nondairy` | `milk` | `milk, nondairy \| nondairy milk` |
| `beans, green` | `beans` | `beans, green \| green beans` |
| `beans, dried` | `beans` | `beans, dried \| dried beans` |
| `beans, long` | `beans` | `beans, long \| long beans` |
| `beans, fermented black` | `beans` | `beans, fermented black \| fermented black beans` |
| `lentils, french` | `lentils` | `lentils, french \| french lentils` |
| `garlic, green` | `garlic` | `garlic, green \| green garlic` |
| `greens, mesclun` | `greens` | `greens, mesclun \| mesclun greens` |
| `greens, bitter` | `greens` | `greens, bitter \| bitter greens` |
| `greens, salad` | `greens` | `greens, salad \| salad greens` |
| `greens, daikon` | `greens` | `greens, daikon \| daikon greens` |
| `vinegar, rice` | `vinegar` | `vinegar, rice \| rice vinegar` |
| `vinegar, apple cider` | `vinegar` | `vinegar, apple cider \| apple cider vinegar` |
| `vinegar, sherry` | `vinegar` | `vinegar, sherry \| sherry vinegar` |
| `oil, truffle` | `oil` | `oil, truffle \| truffle oil` |
| `sugar, brown` | `sugar` | `sugar, brown \| brown sugar` |
| `wine, dry white` | `wine` | `wine, dry white \| dry white wine` |
| `potatoes, new` | `potatoes` | `potatoes, new \| new potatoes` |
| `squash, acorn` | `squash` | `squash, acorn \| acorn squash` |
| `squash, butternut` | `squash` | `squash, butternut \| butternut squash` |
| `truffles, white` | `truffles` | `truffles, white \| white truffles` |
| `truffles, black` | `truffles` | `truffles, black \| black truffles` |
| `pastes, olive` | `pastes` | `pastes, olive \| olive pastes` |
| `tortillas, corn` | `tortillas` | `tortillas, corn \| corn tortillas` |
| `flour, chickpea` | `flour` | `flour, chickpea \| chickpea flour` |
| `savory, winter` | `savory` | `savory, winter \| winter savory` |
| `artichokes, jerusalem` | `artichokes` | `artichokes, jerusalem \| jerusalem artichokes` |
| `orange, blood` | `orange` | `orange, blood \| blood orange` |
| `butter, spiced` | `butter` | `butter, spiced \| spiced butter` |
| `water, soda` | `water` | `water, soda \| soda water` |
| `cakes, yuca` | `cakes` | `cakes, yuca \| yuca cakes` |
| `chips, yuca` | `chips` | `chips, yuca \| yuca chips` |
| `fries, yuca` | `fries` | `fries, yuca \| yuca fries` |
| `loaves, vegetarian` | `loaves` | `loaves, vegetarian \| vegetarian loaves` |
| `fruit, dried` | `fruit` | `fruit, dried \| dried fruit` |
| `fruit, tropical` | `fruit` | `fruit, tropical \| tropical fruit` |
| `vegetables, roasted` | `vegetables` | `vegetables, roasted \| roasted vegetables` |
| `flowers, edible` | `flowers` | `flowers, edible \| edible flowers` |
| `salads, fruit` | `salads` | `salads, fruit \| fruit salads` |
| `smoke, liquid` | `smoke` | `smoke, liquid \| liquid smoke` |
| `carpaccio, mushroom` | `carpaccio` | `carpaccio, mushroom \| mushroom carpaccio` |

Approximate total occurrences across all 29,930 lines: ~150+

### Category 2: Nonsensical inversions from `general_eg_specifics`

These are generated by the qualified-form flip on category→example relationships. **Almost all are harmless noise** — they don't match any title and create no graph edges.

Representative examples (not exhaustive — there are ~100 occurrences):

| Input | Nonsensical extraction | Harmless? |
|---|---|---|
| `desserts, e.g., cakes` | `cakes desserts` | Yes — no title match |
| `desserts, e.g., puddings` | `puddings desserts` | Yes |
| `drinks, e.g., cocktails` | `cocktails drinks` | Yes |
| `drinks, e.g., lemonade` | `lemonade drinks` | Yes |
| `eggs, e.g., omelets` | `omelets eggs` | Yes |
| `eggs, e.g., quiches` | `quiches eggs` | Yes |
| `nuts, e.g., almonds` | `almonds nuts` | Yes |
| `spices, e.g., cloves` | `cloves spices` | Yes |
| `lemon, e.g., juice` | `juice lemon` | Yes |
| `lemon, e.g., zest` | `zest lemon` | Yes |
| `apple, e.g., cider` | `cider apple` | Yes |

Two exceptions that DO match titles and could create spurious edges:

| Input | Bad extraction | Matches title |
|---|---|---|
| `squash, summer or winter` | `winter` (standalone) | Yes — "winter" is not an ingredient |
| `southern (u.s.) cuisine` | `southwestern` (standalone) | Yes — matches cuisine title |

### Category 3: Bare modifiers extracted as standalone words

| Line(s) | Input | Bad extraction |
|---|---|---|
| 585, 20735, 20800, 23979 | `apricots, dried or fresh` / `plums, dried or fresh` / `cranberries, dried or fresh` | `fresh` (standalone) |
| 13654, 14014, 14107 | `squash, summer or winter, e.g., ...` | `winter` (standalone) |
| 17975 | `mushrooms and wild` | `wild` (standalone) |
| 29165 | `tomatoes and sun-dried` | `sun-dried` (standalone) |
| 21035 | `tomatoes, green and sundried` | `sundried` (standalone) |
| 60 | `chiles, e.g., chipotle, or` | `or chiles` / `chiles, or` |

### Category 4: `(u.s.) cuisine` → adjective only

| Line(s) | Input | Got | Should get |
|---|---|---|---|
| 2245, 2329, 3137, 3163, 10775 | `southwestern (u.s.) cuisine` | `southwestern` | `southwestern cuisine` |
| 2922, 11180, 11599, 11656, 26611, 26805, 26913, 26980 | `southern (u.s.) cuisine` | `southern` | `southern cuisine` |
| 10564, 10589, 27218 | `southwest (american) cuisine` / `southwest (u.s.) cuisine` | `southwest` | `southwest cuisine` |
| 194 | `provençal (french) cuisine` | `provençal` | `provençal cuisine` |

### Category 5: Miscellaneous bad extractions

| Line | Input | Got | Issue |
|---|---|---|---|
| 98 | `peanut, yam` | `peanut` | Drops `yam` (legitimate ingredient) |
| 11915 | `pistachios, walnuts` | `pistachios` | Drops `walnuts` |
| 12065 | `grapefruit grapes` | `grapefruit grapes` | Malformed source data — two ingredients without separator |
| 16504 | `curry paste, powder, and spices, and curries, e.g., thai` | `curry paste \| powder \| spices` | `powder` and `spices` bare — should be `curry powder`, `curry spices` |
| 29382 | `oil, canola, olive, sesame` | `canola oil \| oil, canola` | Missing `olive oil` and `sesame oil` |
| 29922 | `stuffed (e.g., with grains) vegetables, e.g., bell peppers, ...` | `stuffed` | Lost base `vegetables` entirely |
| 25012 | `liqueurs with anise/licorice flavor, such as pernod, ricard, sambuca` | `liqueurs with anise` | "with anise" is not part of the ingredient name |
| 29343 | `chard, e.g., feta, swiss` | `chard, feta \| feta chard` | `feta` is an accompaniment, not a type of chard |
| 19133 | `salads, e.g., fruit, quieter` | `salads` | "quieter" is OCR corruption |
| 19135 | `vegetables, quieter` | `vegetables` | "quieter" is OCR corruption |
| 27504, 27860 | `flavor affinities` | `flavor affinities` | Section header, not an ingredient |
| 4025 | `biscuits with sausage and gravy` | `biscuits with sausage` | Multi-word dish parsed oddly |
| 20477 | `macaroni and cheese` | `cheese \| macaroni` | Single dish name split into two |
| 13612 | `ricotta, pine nut` | `ricotta` | Drops `pine nut` qualifier |
| 4352 | `parnips` | `parnips` | Source data typo (should be "parsnips") |
| 23993 | `cloves coffee` | `cloves coffee` | Missing separator in source |
