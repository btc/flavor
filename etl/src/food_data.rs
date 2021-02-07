use trie_rs::{TrieBuilder, Trie};

pub fn new_trie() -> Trie<u8> {
    let mut t = TrieBuilder::new();
    for line in TITLES_SUPPLEMENTARY.lines() {
        t.push(line);
    }
    return t.build();
}

#[cfg(test)]
mod food_data {
    use super::*;
    use anyhow::anyhow;
    use literal::{set, SetLiteral};
    use nom::bytes::complete::{tag, take_until};
    use nom::character::complete::anychar;
    use nom::combinator::map;
    use nom::error::VerboseError;
    use nom::multi::separated_list1;
    use nom::sequence::delimited;
    use nom::IResult;
    use std::collections::HashSet;
    use std::fmt::Debug;
    use std::fs;

    #[test]
    fn test_convert_file() -> anyhow::Result<()> {
        fn food_desc_line(i: &str) -> IResult<&str, &str> {
            map(
                separated_list1(tag("^"), delimited(tag("~"), take_until("~"), tag("~"))),
                |list: Vec<&str>| *list.get(2).unwrap(),
            )(i)
        }

        let line = "~01141~^~0100~^~Egg, turkey, whole, fresh, raw~^~EGG,TURKEY,WHL,FRSH,RAW~^~~^~~^~~^~Shell~^12^~~^6.25^4.36^9.02^3.68";
        let name = "/Users/btc/Projects/src/flavordb/etl/food_data.txt";
        let out_file = "/Users/btc/Projects/src/flavordb/etl/food_data.parsed.txt";
        let file = fs::read_to_string(name)?;
        let mut output = Vec::new();
        for line in file.lines() {
            let (_, out) = food_desc_line(line).map_err(|e| anyhow!("{}", e))?;
            output.push(out.to_lowercase().to_string());
        }

        let data = output.join("\n");
        fs::write(out_file, data);

        Ok(())
    }

    #[test]
    fn test_trie() -> anyhow::Result<()> {
        let t = new_trie();
        assert_eq!(true, t.predictive_search("abi").len() > 0);
        assert_eq!(false, t.predictive_search("fdfjksdjfklsd").len() > 0);
        Ok(())
    }
}

const TITLES_SUPPLEMENTARY: &str = r#"
pepper, bell
palm, hearts of
eggs, green
eggs, nice green

abiyuch, raw
acerola juice, raw
acerola, (west indian cherry), raw
acorn stew (apache)
agave, cooked (southwest)
agave, dried (southwest)
agave, raw (southwest)
agutuk, fish with shortening (alaskan ice cream) (alaska native)
agutuk, fish/berry with seal oil (alaskan ice cream) (alaska native)
agutuk, meat-caribou (alaskan ice cream) (alaska native)
alcoholic beverage, beer, light
alcoholic beverage, beer, light, bud light
alcoholic beverage, beer, light, budweiser select
alcoholic beverage, beer, light, higher alcohol
alcoholic beverage, beer, light, low carb
alcoholic beverage, beer, regular, all
alcoholic beverage, beer, regular, budweiser
alcoholic beverage, creme de menthe, 72 proof
alcoholic beverage, daiquiri, canned
alcoholic beverage, daiquiri, prepared-from-recipe
alcoholic beverage, distilled, all (gin, rum, vodka, whiskey) 100 proof
alcoholic beverage, distilled, all (gin, rum, vodka, whiskey) 80 proof
alcoholic beverage, distilled, all (gin, rum, vodka, whiskey) 86 proof
alcoholic beverage, distilled, all (gin, rum, vodka, whiskey) 90 proof
alcoholic beverage, distilled, all (gin, rum, vodka, whiskey) 94 proof
alcoholic beverage, distilled, gin, 90 proof
alcoholic beverage, distilled, rum, 80 proof
alcoholic beverage, distilled, vodka, 80 proof
alcoholic beverage, distilled, whiskey, 86 proof
alcoholic beverage, liqueur, coffee with cream, 34 proof
alcoholic beverage, liqueur, coffee, 53 proof
alcoholic beverage, liqueur, coffee, 63 proof
alcoholic beverage, malt beer, hard lemonade
alcoholic beverage, pina colada, canned
alcoholic beverage, pina colada, prepared-from-recipe
alcoholic beverage, rice (sake)
alcoholic beverage, tequila sunrise, canned
alcoholic beverage, whiskey sour
alcoholic beverage, whiskey sour, canned
alcoholic beverage, whiskey sour, prepared from item 14028
alcoholic beverage, whiskey sour, prepared with water, whiskey and powder mix
alcoholic beverage, wine, cooking
alcoholic beverage, wine, dessert, dry
alcoholic beverage, wine, dessert, sweet
alcoholic beverage, wine, light
alcoholic beverage, wine, table, all
alcoholic beverage, wine, table, red
alcoholic beverage, wine, table, red, barbera
alcoholic beverage, wine, table, red, burgundy
alcoholic beverage, wine, table, red, cabernet franc
alcoholic beverage, wine, table, red, cabernet sauvignon
alcoholic beverage, wine, table, red, carignane
alcoholic beverage, wine, table, red, claret
alcoholic beverage, wine, table, red, gamay
alcoholic beverage, wine, table, red, lemberger
alcoholic beverage, wine, table, red, merlot
alcoholic beverage, wine, table, red, mouvedre
alcoholic beverage, wine, table, red, petite sirah
alcoholic beverage, wine, table, red, pinot noir
alcoholic beverage, wine, table, red, sangiovese
alcoholic beverage, wine, table, red, syrah
alcoholic beverage, wine, table, red, zinfandel
alcoholic beverage, wine, table, white
alcoholic beverage, wine, table, white, chardonnay
alcoholic beverage, wine, table, white, chenin blanc
alcoholic beverage, wine, table, white, fume blanc
alcoholic beverage, wine, table, white, gewurztraminer
alcoholic beverage, wine, table, white, late harvest
alcoholic beverage, wine, table, white, late harvest, gewurztraminer
alcoholic beverage, wine, table, white, muller thurgau
alcoholic beverage, wine, table, white, muscat
alcoholic beverage, wine, table, white, pinot blanc
alcoholic beverage, wine, table, white, pinot gris (grigio)
alcoholic beverage, wine, table, white, riesling
alcoholic beverage, wine, table, white, sauvignon blanc
alcoholic beverage, wine, table, white, semillon
alcoholic beverages, beer, higher alcohol
alcoholic beverages, wine, rose
alfalfa seeds, sprouted, raw
amaranth grain, cooked
amaranth grain, uncooked
amaranth leaves, cooked, boiled, drained, with salt
amaranth leaves, cooked, boiled, drained, without salt
amaranth leaves, raw
andrea's, gluten free soft dinner roll
animal fat, bacon grease
apple juice, canned or bottled, unsweetened, with added ascorbic acid
apple juice, canned or bottled, unsweetened, with added ascorbic acid, calcium, and potassium
apple juice, canned or bottled, unsweetened, without added ascorbic acid
apple juice, frozen concentrate, unsweetened, diluted with 3 volume water without added ascorbic acid
apple juice, frozen concentrate, unsweetened, diluted with 3 volume water, with added ascorbic acid
apple juice, frozen concentrate, unsweetened, undiluted, with added ascorbic acid
apple juice, frozen concentrate, unsweetened, undiluted, without added ascorbic acid
applebee's, 9 oz house sirloin steak
applebee's, chicken tenders platter
applebee's, chicken tenders, from kids' menu
applebee's, chili
applebee's, coleslaw
applebee's, crunchy onion rings
applebee's, double crunch shrimp
applebee's, fish, hand battered
applebee's, french fries
applebee's, kraft, macaroni & cheese, from kid's menu
applebee's, mozzarella sticks
apples, canned, sweetened, sliced, drained, heated
apples, canned, sweetened, sliced, drained, unheated
apples, dehydrated (low moisture), sulfured, stewed
apples, dehydrated (low moisture), sulfured, uncooked
apples, dried, sulfured, stewed, with added sugar
apples, dried, sulfured, stewed, without added sugar
apples, dried, sulfured, uncooked
apples, frozen, unsweetened, heated
apples, frozen, unsweetened, unheated
apples, raw, fuji, with skin
apples, raw, gala, with skin
apples, raw, golden delicious, with skin
apples, raw, granny smith, with skin
apples, raw, red delicious, with skin
apples, raw, with skin
apples, raw, without skin
apples, raw, without skin, cooked, boiled
apples, raw, without skin, cooked, microwave
applesauce, canned, sweetened, with salt
applesauce, canned, sweetened, without salt (includes usda commodity)
applesauce, canned, unsweetened, with added ascorbic acid
applesauce, canned, unsweetened, without added ascorbic acid (includes usda commodity)
apricot nectar, canned, with added ascorbic acid
apricot nectar, canned, without added ascorbic acid
apricots, canned, extra heavy syrup pack, without skin, solids and liquids
apricots, canned, extra light syrup pack, with skin, solids and liquids
apricots, canned, heavy syrup pack, with skin, solids and liquids
apricots, canned, heavy syrup pack, without skin, solids and liquids
apricots, canned, heavy syrup, drained
apricots, canned, juice pack, with skin, solids and liquids
apricots, canned, light syrup pack, with skin, solids and liquids
apricots, canned, water pack, with skin, solids and liquids
apricots, canned, water pack, without skin, solids and liquids
apricots, dehydrated (low-moisture), sulfured, stewed
apricots, dehydrated (low-moisture), sulfured, uncooked
apricots, dried, sulfured, stewed, with added sugar
apricots, dried, sulfured, stewed, without added sugar
apricots, dried, sulfured, uncooked
apricots, frozen, sweetened
apricots, raw
arby's, roast beef sandwich, classic
archway home style cookies, chocolate chip ice box
archway home style cookies, coconut macaroon
archway home style cookies, date filled oatmeal
archway home style cookies, dutch cocoa
archway home style cookies, frosty lemon
archway home style cookies, iced molasses
archway home style cookies, iced oatmeal
archway home style cookies, molasses
archway home style cookies, oatmeal
archway home style cookies, oatmeal raisin
archway home style cookies, old fashioned molasses
archway home style cookies, old fashioned windmill cookies
archway home style cookies, peanut butter
archway home style cookies, raspberry filled
archway home style cookies, reduced fat ginger snaps
archway home style cookies, strawberry filled
archway home style cookies, sugar free oatmeal
arrowhead, cooked, boiled, drained, with salt
arrowhead, cooked, boiled, drained, without salt
arrowhead, raw
arrowroot flour
arrowroot, raw
artichokes, (globe or french), cooked, boiled, drained, with salt
artichokes, (globe or french), cooked, boiled, drained, without salt
artichokes, (globe or french), frozen, cooked, boiled, drained, with salt
artichokes, (globe or french), frozen, cooked, boiled, drained, without salt
artichokes, (globe or french), frozen, unprepared
artichokes, (globe or french), raw
artificial blueberry muffin mix, dry
arugula, raw
ascidians (tunughnak) (alaska native)
asparagus, canned, drained solids
asparagus, canned, no salt added, solids and liquids
asparagus, canned, regular pack, solids and liquids
asparagus, cooked, boiled, drained
asparagus, cooked, boiled, drained, with salt
asparagus, frozen, cooked, boiled, drained, with salt
asparagus, frozen, cooked, boiled, drained, without salt
asparagus, frozen, unprepared
asparagus, raw
austin, cheddar cheese on cheese crackers, sandwich-type
austin, cheddar cheese on cheese crackers, sandwich-type, reduced fat
austin, cheddar cheese on wafer crackers, sandwich-type
austin, cheddar cheese on wheat crackers, sandwich-type
austin, chocolatey peanut butter crackers, sandwich-type
austin, grilled cheese on wafer crackers, sandwich-type
austin, pb & j crackers, sandwich-type
austin, peanut butter on cheese crackers, sandwich-type
austin, peanut butter on cheese crackers, sandwich-type, reduced fat
austin, peanut butter on toasty crackers, sandwich-type
austin, peanut butter on toasty crackers, sandwich-type, reduced fat
avocados, raw, all commercial varieties
avocados, raw, california
avocados, raw, florida
babyfood, apple yogurt dessert, strained
babyfood, apple-banana juice
babyfood, apple-cranberry juice
babyfood, apples with ham, strained
babyfood, apples, dices, toddler
babyfood, baby mum mum rice biscuits
babyfood, baked product, finger snacks cereal fortified
babyfood, banana apple dessert, strained
babyfood, banana juice with low fat yogurt
babyfood, banana no tapioca, strained
babyfood, banana with mixed berries, strained
babyfood, beverage, gerber graduate fruit splashers
babyfood, carrots and beef, strained
babyfood, carrots, toddler
babyfood, cereal, barley, dry fortified
babyfood, cereal, barley, prepared with whole milk
babyfood, cereal, brown rice, dry, instant
babyfood, cereal, egg yolks and bacon, junior
babyfood, cereal, high protein, prepared with whole milk
babyfood, cereal, high protein, with apple and orange, dry
babyfood, cereal, high protein, with apple and orange, prepared with whole milk
babyfood, cereal, mixed, dry fortified
babyfood, cereal, mixed, prepared with whole milk
babyfood, cereal, mixed, with applesauce and bananas, junior
babyfood, cereal, mixed, with applesauce and bananas, strained
babyfood, cereal, mixed, with bananas, dry
babyfood, cereal, mixed, with bananas, prepared with whole milk
babyfood, cereal, mixed, with honey, prepared with whole milk
babyfood, cereal, oatmeal, dry fortified
babyfood, cereal, oatmeal, prepared with whole milk
babyfood, cereal, oatmeal, with applesauce and bananas, junior
babyfood, cereal, oatmeal, with applesauce and bananas, strained
babyfood, cereal, oatmeal, with bananas, dry
babyfood, cereal, oatmeal, with bananas, prepared with whole milk
babyfood, cereal, oatmeal, with honey, dry
babyfood, cereal, oatmeal, with honey, prepared with whole milk
babyfood, cereal, rice with pears and apple, dry, instant fortified
babyfood, cereal, rice, dry fortified
babyfood, cereal, rice, prepared with whole milk
babyfood, cereal, rice, with applesauce and bananas, strained
babyfood, cereal, rice, with bananas, dry
babyfood, cereal, rice, with bananas, prepared with whole milk
babyfood, cereal, rice, with honey, prepared with whole milk
babyfood, cereal, whole wheat, with apples, dry fortified
babyfood, cereal, with egg yolks, junior
babyfood, cereal, with egg yolks, strained
babyfood, cereal, with eggs, strained
babyfood, cherry cobbler, junior
babyfood, cookie, baby, fruit
babyfood, cookies
babyfood, cookies, arrowroot
babyfood, corn and sweet potatoes, strained
babyfood, crackers, vegetable
babyfood, dessert, banana pudding, strained
babyfood, dessert, banana yogurt, strained
babyfood, dessert, blueberry yogurt, strained
babyfood, dessert, cherry vanilla pudding, junior
babyfood, dessert, cherry vanilla pudding, strained
babyfood, dessert, custard pudding, vanilla, junior
babyfood, dessert, custard pudding, vanilla, strained
babyfood, dessert, dutch apple, junior
babyfood, dessert, dutch apple, strained
babyfood, dessert, fruit dessert, without ascorbic acid, junior
babyfood, dessert, fruit dessert, without ascorbic acid, strained
babyfood, dessert, fruit pudding, orange, strained
babyfood, dessert, fruit pudding, pineapple, strained
babyfood, dessert, peach cobbler, junior
babyfood, dessert, peach cobbler, strained
babyfood, dessert, peach melba, junior
babyfood, dessert, peach melba, strained
babyfood, dessert, peach yogurt
babyfood, dessert, tropical fruit, junior
babyfood, dinner, apples and chicken, strained
babyfood, dinner, beef and rice, toddler
babyfood, dinner, beef lasagna, toddler
babyfood, dinner, beef noodle, junior
babyfood, dinner, beef noodle, strained
babyfood, dinner, beef stew, toddler
babyfood, dinner, beef with vegetables
babyfood, dinner, broccoli and chicken, junior
babyfood, dinner, chicken and noodle with vegetables, toddler
babyfood, dinner, chicken and rice
babyfood, dinner, chicken noodle, junior
babyfood, dinner, chicken noodle, strained
babyfood, dinner, chicken soup, strained
babyfood, dinner, chicken stew, toddler
babyfood, dinner, macaroni and cheese, junior
babyfood, dinner, macaroni and cheese, strained
babyfood, dinner, macaroni and tomato and beef, junior
babyfood, dinner, macaroni and tomato and beef, strained
babyfood, dinner, macaroni, beef and tomato sauce, toddler
babyfood, dinner, mixed vegetable, junior
babyfood, dinner, mixed vegetable, strained
babyfood, dinner, pasta with vegetables
babyfood, dinner, potatoes with cheese and ham, toddler
babyfood, dinner, spaghetti and tomato and meat, junior
babyfood, dinner, spaghetti and tomato and meat, toddler
babyfood, dinner, sweet potatoes and chicken, strained
babyfood, dinner, turkey and rice, junior
babyfood, dinner, turkey and rice, strained
babyfood, dinner, turkey, rice, and vegetables, toddler
babyfood, dinner, vegetables and bacon, strained
babyfood, dinner, vegetables and beef, junior
babyfood, dinner, vegetables and beef, strained
babyfood, dinner, vegetables and chicken, junior
babyfood, dinner, vegetables and dumplings and beef, junior
babyfood, dinner, vegetables and dumplings and beef, strained
babyfood, dinner, vegetables and ham, junior
babyfood, dinner, vegetables and ham, strained
babyfood, dinner, vegetables and lamb, junior
babyfood, dinner, vegetables and lamb, strained
babyfood, dinner, vegetables and noodles and turkey, junior
babyfood, dinner, vegetables and noodles and turkey, strained
babyfood, dinner, vegetables and turkey, junior
babyfood, dinner, vegetables and turkey, strained
babyfood, dinner, vegetables chicken, strained
babyfood, dinner, vegetables, noodles and chicken, junior
babyfood, dinner, vegetables, noodles and chicken, strained
babyfood, fortified cereal bar, fruit filling
babyfood, fruit and vegetable, apple and sweet potato
babyfood, fruit dessert, mango with tapioca
babyfood, fruit supreme dessert
babyfood, fruit, apple and blueberry, junior
babyfood, fruit, apple and blueberry, strained
babyfood, fruit, apple and raspberry, junior
babyfood, fruit, apple and raspberry, strained
babyfood, fruit, applesauce and apricots, junior
babyfood, fruit, applesauce and apricots, strained
babyfood, fruit, applesauce and cherries, junior
babyfood, fruit, applesauce and cherries, strained
babyfood, fruit, applesauce and pineapple, junior
babyfood, fruit, applesauce and pineapple, strained
babyfood, fruit, applesauce with banana, junior
babyfood, fruit, applesauce, junior
babyfood, fruit, applesauce, strained
babyfood, fruit, apricot with tapioca, junior
babyfood, fruit, apricot with tapioca, strained
babyfood, fruit, banana and strawberry, junior
babyfood, fruit, bananas and pineapple with tapioca, junior
babyfood, fruit, bananas and pineapple with tapioca, strained
babyfood, fruit, bananas with apples and pears, strained
babyfood, fruit, bananas with tapioca, junior
babyfood, fruit, bananas with tapioca, strained
babyfood, fruit, guava and papaya with tapioca, strained
babyfood, fruit, papaya and applesauce with tapioca, strained
babyfood, fruit, peaches, junior
babyfood, fruit, peaches, strained
babyfood, fruit, pears and pineapple, junior
babyfood, fruit, pears and pineapple, strained
babyfood, fruit, pears, junior
babyfood, fruit, pears, strained
babyfood, fruit, plums with tapioca, without ascorbic acid, junior
babyfood, fruit, plums with tapioca, without ascorbic acid, strained
babyfood, fruit, prunes with tapioca, without ascorbic acid, junior
babyfood, fruit, prunes with tapioca, without ascorbic acid, strained
babyfood, fruit, tutti frutti, junior
babyfood, fruit, tutti frutti, strained
babyfood, gerber, 2nd foods, apple, carrot and squash, organic
babyfood, gerber, 3rd foods, apple, mango and kiwi
babyfood, gerber, banana with orange medley
babyfood, grape juice, no sugar, canned
babyfood, green beans and turkey, strained
babyfood, green beans, dices, toddler
babyfood, juice treats, fruit medley, toddler
babyfood, juice, apple
babyfood, juice, apple - cherry
babyfood, juice, apple and cherry
babyfood, juice, apple and grape
babyfood, juice, apple and peach
babyfood, juice, apple and plum
babyfood, juice, apple and prune
babyfood, juice, apple, with calcium
babyfood, juice, apple-sweet potato
babyfood, juice, fruit punch, with calcium
babyfood, juice, mixed fruit
babyfood, juice, orange
babyfood, juice, orange and apple
babyfood, juice, orange and apple and banana
babyfood, juice, orange and apricot
babyfood, juice, orange and banana
babyfood, juice, orange and pineapple
babyfood, juice, orange-carrot
babyfood, juice, pear
babyfood, juice, prune and orange
babyfood, macaroni and cheese, toddler
babyfood, mashed cheddar potatoes and broccoli, toddlers
babyfood, meat, beef with vegetables, toddler
babyfood, meat, beef, junior
babyfood, meat, beef, strained
babyfood, meat, chicken sticks, junior
babyfood, meat, chicken, junior
babyfood, meat, chicken, strained
babyfood, meat, ham, junior
babyfood, meat, ham, strained
babyfood, meat, lamb, junior
babyfood, meat, lamb, strained
babyfood, meat, meat sticks, junior
babyfood, meat, pork, strained
babyfood, meat, turkey sticks, junior
babyfood, meat, turkey, junior
babyfood, meat, turkey, strained
babyfood, meat, veal, strained
babyfood, mixed fruit juice with low fat yogurt
babyfood, mixed fruit yogurt, strained
babyfood, multigrain whole grain cereal, dry fortified
babyfood, oatmeal cereal with fruit, dry, instant, toddler fortified
babyfood, peaches, dices, toddler
babyfood, pears, dices, toddler
babyfood, peas and brown rice
babyfood, peas, dices, toddler
babyfood, plums, bananas and rice, strained
babyfood, potatoes, toddler
babyfood, pretzels
babyfood, prunes, without vitamin c, strained
babyfood, ravioli, cheese filled, with tomato sauce
babyfood, rice and apples, dry
babyfood, snack, gerber graduate fruit  strips, real fruit bars
babyfood, snack, gerber graduate yogurt melts
babyfood, snack, gerber, graduates, lil crunchies, baked whole grain corn snack
babyfood, teething biscuits
babyfood, tropical fruit medley
babyfood, vegetable and brown rice, strained
babyfood, vegetable, butternut squash and corn
babyfood, vegetable, green beans and potatoes
babyfood, vegetables, beets, strained
babyfood, vegetables, carrots, junior
babyfood, vegetables, carrots, strained
babyfood, vegetables, corn, creamed, junior
babyfood, vegetables, corn, creamed, strained
babyfood, vegetables, garden vegetable, strained
babyfood, vegetables, green beans, junior
babyfood, vegetables, green beans, strained
babyfood, vegetables, mix vegetables junior
babyfood, vegetables, mix vegetables strained
babyfood, vegetables, peas, strained
babyfood, vegetables, spinach, creamed, strained
babyfood, vegetables, squash, junior
babyfood, vegetables, squash, strained
babyfood, vegetables, sweet potatoes strained
babyfood, vegetables, sweet potatoes, junior
babyfood, water, bottled, gerber, without added fluoride.
babyfood, yogurt, whole milk, with fruit, multigrain cereal and added dha fortified
babyfood, yogurt, whole milk, with fruit, multigrain cereal and added iron fortified
bacon and beef sticks
bacon bits, meatless
bacon, meatless
bacon, pre-sliced, reduced/low sodium, unprepared
bacon, turkey, low sodium
bagels, cinnamon-raisin
bagels, cinnamon-raisin, toasted
bagels, egg
bagels, multigrain
bagels, oat bran
bagels, plain, enriched, with calcium propionate (includes onion, poppy, sesame)
bagels, plain, enriched, with calcium propionate (includes onion, poppy, sesame), toasted
bagels, plain, enriched, without calcium propionate (includes onion, poppy, sesame)
bagels, plain, unenriched, with calcium propionate (includes onion, poppy, sesame)
bagels, plain, unenriched, without calcium propionate(includes onion, poppy, sesame)
bagels, wheat
bagels, whole grain white
baking chocolate, mars snackfood us, m&m's milk chocolate mini baking bits
baking chocolate, mars snackfood us, m&m's semisweet chocolate mini baking bits
baking chocolate, mexican, squares
baking chocolate, unsweetened, liquid
baking chocolate, unsweetened, squares
balsam-pear (bitter gourd), leafy tips, cooked, boiled, drained, with salt
balsam-pear (bitter gourd), leafy tips, cooked, boiled, drained, without salt
balsam-pear (bitter gourd), leafy tips, raw
balsam-pear (bitter gourd), pods, cooked, boiled, drained, with salt
balsam-pear (bitter gourd), pods, cooked, boiled, drained, without salt
balsam-pear (bitter gourd), pods, raw
bamboo shoots, canned, drained solids
bamboo shoots, cooked, boiled, drained, with salt
bamboo shoots, cooked, boiled, drained, without salt
bamboo shoots, raw
bananas, dehydrated, or banana powder
bananas, raw
banquet, salisbury steak with gravy, family size, frozen, unprepared
barbara dee, winter mints cookies
barbecue loaf, pork, beef
barley flour or meal
barley malt flour
barley, hulled
barley, pearled, cooked
barley, pearled, raw
basil, fresh
beans, adzuki, mature seed, cooked, boiled, with salt
beans, adzuki, mature seeds, canned, sweetened
beans, adzuki, mature seeds, cooked, boiled, without salt
beans, adzuki, mature seeds, raw
beans, baked, canned, no salt added
beans, baked, canned, plain or vegetarian
beans, baked, canned, with beef
beans, baked, canned, with franks
beans, baked, canned, with pork
beans, baked, canned, with pork and sweet sauce
beans, baked, canned, with pork and tomato sauce
beans, baked, home prepared
beans, black turtle, mature seeds, canned
beans, black turtle, mature seeds, cooked, boiled, with salt
beans, black turtle, mature seeds, cooked, boiled, without salt
beans, black turtle, mature seeds, raw
beans, black, mature seeds, canned, low sodium
beans, black, mature seeds, cooked, boiled, with salt
beans, black, mature seeds, cooked, boiled, without salt
beans, black, mature seeds, raw
beans, chili, barbecue, ranch style, cooked
beans, cranberry (roman), mature seeds, canned
beans, cranberry (roman), mature seeds, cooked, boiled, with salt
beans, cranberry (roman), mature seeds, cooked, boiled, without salt
beans, cranberry (roman), mature seeds, raw
beans, fava, in pod, raw
beans, french, mature seeds, cooked, boiled, with salt
beans, french, mature seeds, cooked, boiled, without salt
beans, french, mature seeds, raw
beans, great northern, mature seeds, canned
beans, great northern, mature seeds, canned, low sodium
beans, great northern, mature seeds, cooked, boiled, with salt
beans, great northern, mature seeds, cooked, boiled, without salt
beans, great northern, mature seeds, raw
beans, kidney, all types, mature seeds, canned
beans, kidney, all types, mature seeds, cooked, boiled, with salt
beans, kidney, all types, mature seeds, cooked, boiled, without salt
beans, kidney, all types, mature seeds, raw
beans, kidney, california red, mature seeds, cooked, boiled, with salt
beans, kidney, california red, mature seeds, cooked, boiled, without salt
beans, kidney, california red, mature seeds, raw
beans, kidney, mature seeds, sprouted, cooked, boiled, drained, with salt
beans, kidney, mature seeds, sprouted, cooked, boiled, drained, without salt
beans, kidney, mature seeds, sprouted, raw
beans, kidney, red, mature seeds, canned, drained solids
beans, kidney, red, mature seeds, canned, drained solids, rinsed in tap water
beans, kidney, red, mature seeds, canned, solids and liquid, low sodium
beans, kidney, red, mature seeds, canned, solids and liquids
beans, kidney, red, mature seeds, cooked, boiled, with salt
beans, kidney, red, mature seeds, cooked, boiled, without salt
beans, kidney, red, mature seeds, raw
beans, kidney, royal red, mature seeds, cooked, boiled with salt
beans, kidney, royal red, mature seeds, cooked, boiled, without salt
beans, kidney, royal red, mature seeds, raw
beans, liquid from stewed kidney beans
beans, mung, mature seeds, sprouted, canned, drained solids
beans, navy, mature seeds, canned
beans, navy, mature seeds, cooked, boiled, with salt
beans, navy, mature seeds, cooked, boiled, without salt
beans, navy, mature seeds, raw
beans, navy, mature seeds, sprouted, cooked, boiled, drained, with salt
beans, navy, mature seeds, sprouted, cooked, boiled, drained, without salt
beans, navy, mature seeds, sprouted, raw
beans, pink, mature seeds, cooked, boiled, with salt
beans, pink, mature seeds, cooked, boiled, without salt
beans, pink, mature seeds, raw
beans, pinto, canned, drained solids
beans, pinto, immature seeds, frozen, cooked, boiled, drained, with salt
beans, pinto, immature seeds, frozen, cooked, boiled, drained, without salt
beans, pinto, immature seeds, frozen, unprepared
beans, pinto, mature seeds, canned, drained solids, rinsed in tap water
beans, pinto, mature seeds, canned, solids and liquids
beans, pinto, mature seeds, canned, solids and liquids, low sodium
beans, pinto, mature seeds, cooked, boiled, with salt
beans, pinto, mature seeds, cooked, boiled, without salt
beans, pinto, mature seeds, raw
beans, pinto, mature seeds, sprouted, cooked, boiled, drained, with salt
beans, pinto, mature seeds, sprouted, cooked, boiled, drained, without salt
beans, pinto, mature seeds, sprouted, raw
beans, shellie, canned, solids and liquids
beans, small white, mature seeds, cooked, boiled, with salt
beans, small white, mature seeds, cooked, boiled, without salt
beans, small white, mature seeds, raw
beans, snap, canned, all styles, seasoned, solids and liquids
beans, snap, green, canned, no salt added, drained solids
beans, snap, green, canned, no salt added, solids and liquids
beans, snap, green, canned, regular pack, drained solids
beans, snap, green, canned, regular pack, solids and liquids
beans, snap, green, cooked, boiled, drained, with salt
beans, snap, green, cooked, boiled, drained, without salt
beans, snap, green, frozen, all styles, microwaved
beans, snap, green, frozen, all styles, unprepared
beans, snap, green, frozen, cooked, boiled, drained without salt
beans, snap, green, frozen, cooked, boiled, drained, with salt
beans, snap, green, microwaved
beans, snap, green, raw
beans, snap, yellow, canned, no salt added, drained solids
beans, snap, yellow, canned, no salt added, solids and liquids
beans, snap, yellow, canned, regular pack, drained solids
beans, snap, yellow, canned, regular pack, solids and liquids
beans, snap, yellow, cooked, boiled, drained, with salt
beans, snap, yellow, cooked, boiled, drained, without salt
beans, snap, yellow, frozen, all styles, unprepared
beans, snap, yellow, frozen, cooked, boiled, drained, with salt
beans, snap, yellow, frozen, cooked, boiled, drained, without salt
beans, snap, yellow, raw
beans, white, mature seeds, canned
beans, white, mature seeds, cooked, boiled, with salt
beans, white, mature seeds, cooked, boiled, without salt
beans, white, mature seeds, raw
beans, yellow, mature seeds, cooked, boiled, with salt
beans, yellow, mature seeds, cooked, boiled, without salt
beans, yellow, mature seeds, raw
bear naked, double chocolate cookies
bear naked, fruit & nut cookies
bear, black, meat (alaska native)
bear, polar, meat, raw (alaska native)
beef composite, separable lean only, trimmed to 1/8" fat, choice, cooked
beef macaroni with tomato sauce, frozen entree, reduced fat
beef pot pie, frozen entree, prepared
beef sausage, fresh, cooked
beef sausage, pre-cooked
beef stew, canned entree
beef, australian, imported, grass-fed,  external fat, raw
beef, australian, imported, grass-fed, ground, 85% lean / 15% fat, raw
beef, australian, imported, grass-fed, loin, tenderloin steak/roast, boneless, separable lean and fat, raw
beef, australian, imported, grass-fed, loin, tenderloin steak/roast, boneless, separable lean only, raw
beef, australian, imported, grass-fed, loin, top loin steak/roast, boneless, separable lean and fat, raw
beef, australian, imported, grass-fed, loin, top loin steak/roast, boneless, separable lean only, raw
beef, australian, imported, grass-fed, loin, top sirloin cap-off steak/roast, boneless, separable lean and fat, raw
beef, australian, imported, grass-fed, loin, top sirloin cap-off steak/roast, boneless, separable lean only, raw
beef, australian, imported, grass-fed, rib, ribeye steak/roast lip-on, boneless, separable lean and fat, raw
beef, australian, imported, grass-fed, rib, ribeye steak/roast lip-on, boneless, separable lean only, raw
beef, australian, imported, grass-fed, round, bottom round steak/roast, boneless, separable lean and fat, raw
beef, australian, imported, grass-fed, round, bottom round steak/roast, boneless, separable lean only, raw
beef, australian, imported, grass-fed, round, top round cap-off steak/roast, boneless, separable lean and fat, raw
beef, australian, imported, grass-fed, round, top round cap-off steak/roast, boneless, separable lean only, raw
beef, australian, imported, grass-fed, seam fat, raw
beef, australian, imported, wagyu, external fat, aust. marble score 4/5, raw
beef, australian, imported, wagyu, external fat, aust. marble score 9, raw
beef, australian, imported, wagyu, loin, tenderloin steak/roast, boneless, separable lean and fat, aust. marble score 4/5, raw
beef, australian, imported, wagyu, loin, tenderloin steak/roast, boneless, separable lean and fat, aust. marble score 9, raw
beef, australian, imported, wagyu, loin, tenderloin steak/roast, boneless, separable lean only, aust. marble score 4/5, raw
beef, australian, imported, wagyu, loin, tenderloin steak/roast, boneless, separable lean only, aust. marble score 9, raw
beef, australian, imported, wagyu, loin, top loin steak/roast, boneless, separable lean and fat, aust. marble score 4/5, raw
beef, australian, imported, wagyu, loin, top loin steak/roast, boneless, separable lean only, aust. marble score 4/5, raw
beef, australian, imported, wagyu, loin, top loin steak/roast, boneless, separable lean only, aust. marble score 9, raw
beef, australian, imported, wagyu, loin, top loin steak/roast, separable lean and fat, aust. marble score 9, raw
beef, australian, imported, wagyu, rib, small end rib steak/roast, boneless, separable lean and fat, aust. marble score 4/5, raw
beef, australian, imported, wagyu, rib, small end rib steak/roast, boneless, separable lean and fat, aust. marble score 9, raw
beef, australian, imported, wagyu, rib, small end rib steak/roast, boneless, separable lean only, aust. marble score 4/5, raw
beef, australian, imported, wagyu, rib, small end rib steak/roast, boneless, separable lean only, aust. marble score 9, raw
beef, australian, imported, wagyu, seam fat, aust. marble score 4/5, raw
beef, australian, imported, wagyu, seam fat, aust. marble score 9, raw
beef, bologna, reduced sodium
beef, bottom sirloin, tri-tip roast, separable lean and fat, trimmed to 0" fat, all grades, cooked, roasted
beef, bottom sirloin, tri-tip roast, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, bottom sirloin, tri-tip roast, separable lean and fat, trimmed to 0" fat, choice, cooked, roasted
beef, bottom sirloin, tri-tip roast, separable lean and fat, trimmed to 0" fat, choice, raw
beef, bottom sirloin, tri-tip roast, separable lean and fat, trimmed to 0" fat, select, cooked, roasted
beef, bottom sirloin, tri-tip roast, separable lean and fat, trimmed to 0" fat, select, raw
beef, bottom sirloin, tri-tip roast, separable lean only, trimmed to 0" fat, all grades, raw
beef, bottom sirloin, tri-tip roast, separable lean only, trimmed to 0" fat, choice, cooked, roasted
beef, bottom sirloin, tri-tip roast, separable lean only, trimmed to 0" fat, choice, raw
beef, bottom sirloin, tri-tip roast, separable lean only, trimmed to 0" fat, select, cooked, roasted
beef, bottom sirloin, tri-tip roast, separable lean only, trimmed to 0" fat, select, raw
beef, brisket, flat half, boneless separable lean only, trimmed to 0" fat, all grades, raw
beef, brisket, flat half, boneless, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, brisket, flat half, boneless, separable lean and fat, trimmed to 0" fat, choice, raw
beef, brisket, flat half, boneless, separable lean and fat, trimmed to 0" fat, select, raw
beef, brisket, flat half, boneless, separable lean only, trimmed to 0" fat, choice, raw
beef, brisket, flat half, boneless, separable lean only, trimmed to 0" fat, select, raw
beef, brisket, flat half, separable lean and fat, trimmed to 0" fat, all grades, cooked, braised
beef, brisket, flat half, separable lean and fat, trimmed to 0" fat, choice, cooked, braised
beef, brisket, flat half, separable lean and fat, trimmed to 0" fat, select, cooked, braised
beef, brisket, flat half, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, braised
beef, brisket, flat half, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, brisket, flat half, separable lean and fat, trimmed to 1/8" fat, choice, cooked, braised
beef, brisket, flat half, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, brisket, flat half, separable lean and fat, trimmed to 1/8" fat, select, cooked, braised
beef, brisket, flat half, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, brisket, flat half, separable lean only, trimmed to 0" fat, all grades, cooked, braised
beef, brisket, flat half, separable lean only, trimmed to 0" fat, choice, cooked, braised
beef, brisket, flat half, separable lean only, trimmed to 0" fat, select, cooked, braised
beef, brisket, flat half, separable lean only, trimmed to 1/8" fat, all grades, cooked, braised
beef, brisket, flat half, separable lean only, trimmed to 1/8" fat, all grades, raw
beef, brisket, flat half, separable lean only, trimmed to 1/8" fat, choice, cooked, braised
beef, brisket, flat half, separable lean only, trimmed to 1/8" fat, choice, raw
beef, brisket, flat half, separable lean only, trimmed to 1/8" fat, select, cooked, braised
beef, brisket, flat half, separable lean only, trimmed to 1/8" fat, select, raw
beef, brisket, point half, separable lean and fat, trimmed to 0" fat, all grades, cooked, braised
beef, brisket, point half, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, braised
beef, brisket, point half, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, brisket, point half, separable lean only, trimmed to 0" fat, all grades, cooked, braised
beef, brisket, whole, separable lean and fat, trimmed to 0" fat, all grades, cooked, braised
beef, brisket, whole, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, braised
beef, brisket, whole, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, brisket, whole, separable lean only, all grades, raw
beef, brisket, whole, separable lean only, trimmed to 0" fat, all grades, cooked, braised
beef, carcass, separable lean and fat, choice, raw
beef, carcass, separable lean and fat, select, raw
beef, chuck eye country-style ribs, boneless, separable lean and fat, trimmed to 0" fat, all grades, cooked, braised
beef, chuck eye country-style ribs, boneless, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, chuck eye country-style ribs, boneless, separable lean and fat, trimmed to 0" fat, choice, cooked, braised
beef, chuck eye country-style ribs, boneless, separable lean and fat, trimmed to 0" fat, choice, raw
beef, chuck eye country-style ribs, boneless, separable lean and fat, trimmed to 0" fat, select, cooked, braised
beef, chuck eye country-style ribs, boneless, separable lean and fat, trimmed to 0" fat, select, raw
beef, chuck eye country-style ribs, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, braised
beef, chuck eye country-style ribs, boneless, separable lean only, trimmed to 0" fat, all grades, raw
beef, chuck eye country-style ribs, boneless, separable lean only, trimmed to 0" fat, choice, cooked, braised
beef, chuck eye country-style ribs, boneless, separable lean only, trimmed to 0" fat, choice, raw
beef, chuck eye country-style ribs, boneless, separable lean only, trimmed to 0" fat, select, cooked, braised
beef, chuck eye country-style ribs, boneless, separable lean only, trimmed to 0" fat, select, raw
beef, chuck eye roast, boneless, america's beef roast, separable lean and fat, trimmed to 0" fat, all grades, cooked, roasted
beef, chuck eye roast, boneless, america's beef roast, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, chuck eye roast, boneless, america's beef roast, separable lean and fat, trimmed to 0" fat, choice, cooked, roasted
beef, chuck eye roast, boneless, america's beef roast, separable lean and fat, trimmed to 0" fat, choice, raw
beef, chuck eye roast, boneless, america's beef roast, separable lean and fat, trimmed to 0" fat, select, cooked, roasted
beef, chuck eye roast, boneless, america's beef roast, separable lean and fat, trimmed to 0" fat, select, raw
beef, chuck eye roast, boneless, america's beef roast, separable lean only, trimmed to 0" fat, all grades, cooked, roasted
beef, chuck eye roast, boneless, america's beef roast, separable lean only, trimmed to 0" fat, all grades, raw
beef, chuck eye roast, boneless, america's beef roast, separable lean only, trimmed to 0" fat, choice, cooked, roasted
beef, chuck eye roast, boneless, america's beef roast, separable lean only, trimmed to 0" fat, choice, raw
beef, chuck eye roast, boneless, america's beef roast, separable lean only, trimmed to 0" fat, select, cooked, roasted
beef, chuck eye roast, boneless, america's beef roast, separable lean only, trimmed to 0" fat, select, raw
beef, chuck eye steak, boneless, separable lean and fat, trimmed to 0" fat, all grades, cooked, grilled
beef, chuck eye steak, boneless, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, chuck eye steak, boneless, separable lean and fat, trimmed to 0" fat, choice, cooked, grilled
beef, chuck eye steak, boneless, separable lean and fat, trimmed to 0" fat, choice, raw
beef, chuck eye steak, boneless, separable lean and fat, trimmed to 0" fat, select, cooked, grilled
beef, chuck eye steak, boneless, separable lean and fat, trimmed to 0" fat, select, raw
beef, chuck eye steak, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, grilled
beef, chuck eye steak, boneless, separable lean only, trimmed to 0" fat, all grades, raw
beef, chuck eye steak, boneless, separable lean only, trimmed to 0" fat, choice, cooked, grilled
beef, chuck eye steak, boneless, separable lean only, trimmed to 0" fat, choice, raw
beef, chuck eye steak, boneless, separable lean only, trimmed to 0" fat, select, cooked, grilled
beef, chuck eye steak, boneless, separable lean only, trimmed to 0" fat, select, raw
beef, chuck for stew, separable lean and fat, all grades, cooked, braised
beef, chuck for stew, separable lean and fat, all grades, raw
beef, chuck for stew, separable lean and fat, choice, cooked, braised
beef, chuck for stew, separable lean and fat, choice, raw
beef, chuck for stew, separable lean and fat, select, cooked, braised
beef, chuck for stew, separable lean and fat, select, raw
beef, chuck, arm pot roast, separable lean and fat, trimmed to 0" fat, all grades, cooked, braised
beef, chuck, arm pot roast, separable lean and fat, trimmed to 0" fat, select, cooked, braised
beef, chuck, arm pot roast, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, braised
beef, chuck, arm pot roast, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, chuck, arm pot roast, separable lean and fat, trimmed to 1/8" fat, choice, cooked, braised
beef, chuck, arm pot roast, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, chuck, arm pot roast, separable lean and fat, trimmed to 1/8" fat, select, cooked, braised
beef, chuck, arm pot roast, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, chuck, arm pot roast, separable lean only, trimmed to 0" fat, choice, cooked, braised
beef, chuck, arm pot roast, separable lean only, trimmed to 0" fat, select, cooked, braised
beef, chuck, arm pot roast, separable lean only, trimmed to 1/8" fat, all grades, cooked, braised
beef, chuck, arm pot roast, separable lean only, trimmed to 1/8" fat, all grades, raw
beef, chuck, arm pot roast, separable lean only, trimmed to 1/8" fat, choice, cooked, braised
beef, chuck, arm pot roast, separable lean only, trimmed to 1/8" fat, choice, raw
beef, chuck, arm pot roast, separable lean only, trimmed to 1/8" fat, select, cooked, braised
beef, chuck, arm pot roast, separable lean only, trimmed to 1/8" fat, select, raw
beef, chuck, blade roast, separable lean and fat, trimmed to 0" fat, all grades, cooked, braised
beef, chuck, blade roast, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, braised
beef, chuck, blade roast, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, chuck, blade roast, separable lean and fat, trimmed to 1/8" fat, choice, cooked, braised
beef, chuck, blade roast, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, chuck, blade roast, separable lean and fat, trimmed to 1/8" fat, select, cooked, braised
beef, chuck, blade roast, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, chuck, blade roast, separable lean only, trimmed to 0" fat, all grades, cooked, braised
beef, chuck, clod roast, separable lean and fat, trimmed to 0" fat, all grades, cooked, roasted
beef, chuck, clod roast, separable lean and fat, trimmed to 0" fat, choice, cooked, roasted
beef, chuck, clod roast, separable lean and fat, trimmed to 0" fat, select, cooked, roasted
beef, chuck, clod roast, separable lean only, trimmed to 0" fat, all grades, cooked, roasted
beef, chuck, clod roast, separable lean only, trimmed to 0" fat, choice, cooked, roasted
beef, chuck, clod roast, separable lean only, trimmed to 0" fat, select, cooked, roasted
beef, chuck, clod roast, separable lean only, trimmed to 1/4" fat, all grades, cooked, roasted
beef, chuck, clod roast, separable lean only, trimmed to 1/4" fat, all grades, raw
beef, chuck, clod steak, separable lean only, trimmed to 1/4" fat, all grades, cooked, braised
beef, chuck, mock tender steak, boneless, separable lean and fat, trimmed to 0" fat, all grades, cooked, braised
beef, chuck, mock tender steak, boneless, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, chuck, mock tender steak, boneless, separable lean and fat, trimmed to 0" fat, choice, cooked, braised
beef, chuck, mock tender steak, boneless, separable lean and fat, trimmed to 0" fat, choice, raw
beef, chuck, mock tender steak, boneless, separable lean and fat, trimmed to 0" fat, select, cooked, braised
beef, chuck, mock tender steak, boneless, separable lean and fat, trimmed to 0" fat, select, raw
beef, chuck, mock tender steak, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, braised
beef, chuck, mock tender steak, boneless, separable lean only, trimmed to 0" fat, all grades, raw
beef, chuck, mock tender steak, boneless, separable lean only, trimmed to 0" fat, choice, cooked, braised
beef, chuck, mock tender steak, boneless, separable lean only, trimmed to 0" fat, choice, raw
beef, chuck, mock tender steak, boneless, separable lean only, trimmed to 0" fat, select, cooked, braised
beef, chuck, mock tender steak, boneless, separable lean only, trimmed to 0" fat, select, raw
beef, chuck, mock tender steak, separable lean and fat, trimmed to 0" fat, all grades, cooked, broiled
beef, chuck, mock tender steak, separable lean and fat, trimmed to 0" fat, usda choice, cooked, broiled
beef, chuck, mock tender steak, separable lean and fat, trimmed to 0" fat, usda select, cooked, broiled
beef, chuck, mock tender steak, separable lean only, trimmed to 0" fat, all grades, cooked, broiled
beef, chuck, mock tender steak, separable lean only, trimmed to 0" fat, choice, cooked, broiled
beef, chuck, mock tender steak, separable lean only, trimmed to 0" fat, select, cooked, broiled
beef, chuck, short ribs, boneless, separable lean and fat, trimmed to 0" fat, all grades, cooked, braised
beef, chuck, short ribs, boneless, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, chuck, short ribs, boneless, separable lean and fat, trimmed to 0" fat, choice, cooked, braised
beef, chuck, short ribs, boneless, separable lean and fat, trimmed to 0" fat, choice, raw
beef, chuck, short ribs, boneless, separable lean and fat, trimmed to 0" fat, select, cooked, braised
beef, chuck, short ribs, boneless, separable lean and fat, trimmed to 0" fat, select, raw
beef, chuck, short ribs, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, braised
beef, chuck, short ribs, boneless, separable lean only, trimmed to 0" fat, all grades, raw
beef, chuck, short ribs, boneless, separable lean only, trimmed to 0" fat, choice, cooked, braised
beef, chuck, short ribs, boneless, separable lean only, trimmed to 0" fat, choice, raw
beef, chuck, short ribs, boneless, separable lean only, trimmed to 0" fat, select, cooked, braised
beef, chuck, short ribs, boneless, separable lean only, trimmed to 0" fat, select, raw
beef, chuck, shoulder clod, shoulder tender, medallion, separable lean and fat, trimmed to 0" fat, all grades, cooked, grilled
beef, chuck, shoulder clod, shoulder tender, medallion, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, chuck, shoulder clod, shoulder tender, medallion, separable lean and fat, trimmed to 0" fat, choice, cooked, grilled
beef, chuck, shoulder clod, shoulder tender, medallion, separable lean and fat, trimmed to 0" fat, choice, raw
beef, chuck, shoulder clod, shoulder tender, medallion, separable lean and fat, trimmed to 0" fat, select, cooked, grilled
beef, chuck, shoulder clod, shoulder tender, medallion, separable lean and fat, trimmed to 0" fat, select, raw
beef, chuck, shoulder clod, shoulder top and center steaks, separable lean and fat, trimmed to 0" fat, all grades, cooked, grilled
beef, chuck, shoulder clod, shoulder top and center steaks, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, chuck, shoulder clod, shoulder top and center steaks, separable lean and fat, trimmed to 0" fat, choice, cooked, grilled
beef, chuck, shoulder clod, shoulder top and center steaks, separable lean and fat, trimmed to 0" fat, choice, raw
beef, chuck, shoulder clod, shoulder top and center steaks, separable lean and fat, trimmed to 0" fat, select, cooked, grilled
beef, chuck, shoulder clod, shoulder top and center steaks, separable lean and fat, trimmed to 0" fat, select, raw
beef, chuck, shoulder clod, top blade, steak, separable lean and fat, trimmed to 0" fat, all grades, cooked, grilled
beef, chuck, shoulder clod, top blade, steak, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, chuck, shoulder clod, top blade, steak, separable lean and fat, trimmed to 0" fat, choice, cooked, grilled
beef, chuck, shoulder clod, top blade, steak, separable lean and fat, trimmed to 0" fat, choice, raw
beef, chuck, shoulder clod, top blade, steak, separable lean and fat, trimmed to 0" fat, select, cooked, grilled
beef, chuck, shoulder clod, top blade, steak, separable lean and fat, trimmed to 0" fat, select, raw
beef, chuck, top blade, separable lean and fat, trimmed to 0" fat, all grades, cooked, broiled
beef, chuck, top blade, separable lean and fat, trimmed to 0" fat, choice, cooked, broiled
beef, chuck, top blade, separable lean and fat, trimmed to 0" fat, select, cooked, broiled
beef, chuck, top blade, separable lean only, trimmed to 0" fat, all grades, cooked, broiled
beef, chuck, top blade, separable lean only, trimmed to 0" fat, choice, cooked, broiled
beef, chuck, top blade, separable lean only, trimmed to 0" fat, select, cooked, broiled
beef, chuck, under blade center steak, boneless, denver cut, separable lean and fat, trimmed to 0" fat, all grades, cooked, grilled
beef, chuck, under blade center steak, boneless, denver cut, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, chuck, under blade center steak, boneless, denver cut, separable lean and fat, trimmed to 0" fat, choice, cooked, grilled
beef, chuck, under blade center steak, boneless, denver cut, separable lean and fat, trimmed to 0" fat, choice, raw
beef, chuck, under blade center steak, boneless, denver cut, separable lean and fat, trimmed to 0" fat, select, cooked, grilled
beef, chuck, under blade center steak, boneless, denver cut, separable lean and fat, trimmed to 0" fat, select, raw
beef, chuck, under blade center steak, boneless, denver cut, separable lean only, trimmed to 0" fat, all grades, cooked, grilled
beef, chuck, under blade center steak, boneless, denver cut, separable lean only, trimmed to 0" fat, all grades, raw
beef, chuck, under blade center steak, boneless, denver cut, separable lean only, trimmed to 0" fat, choice, cooked, grilled
beef, chuck, under blade center steak, boneless, denver cut, separable lean only, trimmed to 0" fat, choice, raw
beef, chuck, under blade center steak, boneless, denver cut, separable lean only, trimmed to 0" fat, select, cooked, grilled
beef, chuck, under blade center steak, boneless, denver cut, separable lean only, trimmed to 0" fat, select, raw
beef, chuck, under blade pot roast or steak, boneless, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, chuck, under blade pot roast or steak, boneless, separable lean and fat, trimmed to 0" fat, choice, raw
beef, chuck, under blade pot roast or steak, boneless, separable lean and fat, trimmed to 0" fat, select, raw
beef, chuck, under blade pot roast or steak, boneless, separable lean only, trimmed to 0" fat, all grades, raw
beef, chuck, under blade pot roast or steak, boneless, separable lean only, trimmed to 0" fat, choice, raw
beef, chuck, under blade pot roast or steak, boneless, separable lean only, trimmed to 0" fat, select, raw
beef, chuck, under blade pot roast, boneless, separable lean and fat, trimmed to 0" fat, all grades, cooked, braised
beef, chuck, under blade pot roast, boneless, separable lean and fat, trimmed to 0" fat, choice, cooked, braised
beef, chuck, under blade pot roast, boneless, separable lean and fat, trimmed to 0" fat, select, cooked, braised
beef, chuck, under blade pot roast, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, braised
beef, chuck, under blade pot roast, boneless, separable lean only, trimmed to 0" fat, choice, cooked, braised
beef, chuck, under blade pot roast, boneless, separable lean only, trimmed to 0" fat, select, cooked, braised
beef, chuck, under blade steak, boneless, separable lean and fat, trimmed to 0" fat, all grades, cooked, braised
beef, chuck, under blade steak, boneless, separable lean and fat, trimmed to 0" fat, choice, cooked, braised
beef, chuck, under blade steak, boneless, separable lean and fat, trimmed to 0" fat, select, cooked, braised
beef, chuck, under blade steak, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, braised
beef, chuck, under blade steak, boneless, separable lean only, trimmed to 0" fat, choice, cooked, braised
beef, chuck, under blade steak, boneless, separable lean only, trimmed to 0" fat, select, cooked, braised
beef, composite of trimmed retail cuts, separable lean and fat, trimmed to 0" fat, all grades, cooked
beef, composite of trimmed retail cuts, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, composite of trimmed retail cuts, separable lean and fat, trimmed to 0" fat, choice, cooked
beef, composite of trimmed retail cuts, separable lean and fat, trimmed to 0" fat, choice, raw
beef, composite of trimmed retail cuts, separable lean and fat, trimmed to 0" fat, select, cooked
beef, composite of trimmed retail cuts, separable lean and fat, trimmed to 0" fat, select, raw
beef, composite of trimmed retail cuts, separable lean and fat, trimmed to 1/8" fat, all grades, cooked
beef, composite of trimmed retail cuts, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, composite of trimmed retail cuts, separable lean and fat, trimmed to 1/8" fat, choice, cooked
beef, composite of trimmed retail cuts, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, composite of trimmed retail cuts, separable lean and fat, trimmed to 1/8" fat, select, cooked
beef, composite of trimmed retail cuts, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, composite of trimmed retail cuts, separable lean only, trimmed to 0" fat, all grades, cooked
beef, composite of trimmed retail cuts, separable lean only, trimmed to 0" fat, all grades, raw
beef, composite of trimmed retail cuts, separable lean only, trimmed to 0" fat, choice, cooked
beef, composite of trimmed retail cuts, separable lean only, trimmed to 0" fat, choice, raw
beef, composite of trimmed retail cuts, separable lean only, trimmed to 0" fat, select, cooked
beef, composite of trimmed retail cuts, separable lean only, trimmed to 0" fat, select, raw
beef, composite of trimmed retail cuts, separable lean only, trimmed to 1/8" fat, all grades, cooked
beef, composite of trimmed retail cuts, separable lean only, trimmed to 1/8" fat, all grades, raw
beef, composite of trimmed retail cuts, separable lean only, trimmed to 1/8" fat, choice, raw
beef, composite of trimmed retail cuts, separable lean only, trimmed to 1/8" fat, select, cooked
beef, composite of trimmed retail cuts, separable lean only, trimmed to 1/8" fat, select, raw
beef, corned beef hash, with potato, canned
beef, cured, breakfast strips, cooked
beef, cured, breakfast strips, raw or unheated
beef, cured, corned beef, brisket, cooked
beef, cured, corned beef, brisket, raw
beef, cured, corned beef, canned
beef, cured, dried
beef, cured, luncheon meat, jellied
beef, cured, pastrami
beef, cured, sausage, cooked, smoked
beef, cured, smoked, chopped beef
beef, flank, steak, separable lean and fat, trimmed to 0" fat, all grades, cooked, broiled
beef, flank, steak, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, flank, steak, separable lean and fat, trimmed to 0" fat, choice, cooked, braised
beef, flank, steak, separable lean and fat, trimmed to 0" fat, choice, cooked, broiled
beef, flank, steak, separable lean and fat, trimmed to 0" fat, choice, raw
beef, flank, steak, separable lean and fat, trimmed to 0" fat, select, cooked, broiled
beef, flank, steak, separable lean and fat, trimmed to 0" fat, select, raw
beef, flank, steak, separable lean only, trimmed to 0" fat, all grades, cooked, broiled
beef, flank, steak, separable lean only, trimmed to 0" fat, all grades, raw
beef, flank, steak, separable lean only, trimmed to 0" fat, choice, cooked, braised
beef, flank, steak, separable lean only, trimmed to 0" fat, choice, cooked, broiled
beef, flank, steak, separable lean only, trimmed to 0" fat, choice, raw
beef, flank, steak, separable lean only, trimmed to 0" fat, select, cooked, broiled
beef, flank, steak, separable lean only, trimmed to 0" fat, select, raw
beef, grass-fed, ground, raw
beef, grass-fed, strip steaks, lean only, raw
beef, ground, 70% lean meat / 30% fat, crumbles, cooked, pan-browned
beef, ground, 70% lean meat / 30% fat, loaf, cooked, baked
beef, ground, 70% lean meat / 30% fat, patty cooked, pan-broiled
beef, ground, 70% lean meat / 30% fat, patty, cooked, broiled
beef, ground, 70% lean meat / 30% fat, raw
beef, ground, 75% lean meat / 25% fat, crumbles, cooked, pan-browned
beef, ground, 75% lean meat / 25% fat, loaf, cooked, baked
beef, ground, 75% lean meat / 25% fat, patty, cooked, broiled
beef, ground, 75% lean meat / 25% fat, patty, cooked, pan-broiled
beef, ground, 75% lean meat / 25% fat, raw
beef, ground, 80% lean meat / 20% fat, crumbles, cooked, pan-browned
beef, ground, 80% lean meat / 20% fat, loaf, cooked, baked
beef, ground, 80% lean meat / 20% fat, patty, cooked, broiled
beef, ground, 80% lean meat / 20% fat, patty, cooked, pan-broiled
beef, ground, 80% lean meat / 20% fat, raw
beef, ground, 85% lean meat / 15% fat, crumbles, cooked, pan-browned
beef, ground, 85% lean meat / 15% fat, loaf, cooked, baked
beef, ground, 85% lean meat / 15% fat, patty, cooked, broiled
beef, ground, 85% lean meat / 15% fat, patty, cooked, pan-broiled
beef, ground, 85% lean meat / 15% fat, raw
beef, ground, 90% lean meat / 10% fat, crumbles, cooked, pan-browned
beef, ground, 90% lean meat / 10% fat, loaf, cooked, baked
beef, ground, 90% lean meat / 10% fat, patty, cooked, broiled
beef, ground, 90% lean meat / 10% fat, patty, cooked, pan-broiled
beef, ground, 90% lean meat / 10% fat, raw
beef, ground, 93% lean meat / 7% fat, crumbles, cooked, pan-browned
beef, ground, 93% lean meat / 7% fat, loaf, cooked, baked
beef, ground, 93% lean meat / 7% fat, patty, cooked, broiled
beef, ground, 93% lean meat / 7% fat, raw
beef, ground, 93% lean meat /7% fat, patty, cooked, pan-broiled
beef, ground, 95% lean meat / 5% fat, crumbles, cooked, pan-browned
beef, ground, 95% lean meat / 5% fat, loaf, cooked, baked
beef, ground, 95% lean meat / 5% fat, patty, cooked, broiled
beef, ground, 95% lean meat / 5% fat, patty, cooked, pan-broiled
beef, ground, 95% lean meat / 5% fat, raw
beef, ground, 97% lean meat / 3% fat, crumbles, cooked, pan-browned
beef, ground, 97% lean meat / 3% fat, loaf, cooked, baked
beef, ground, 97% lean meat / 3% fat, patty, cooked, broiled
beef, ground, 97% lean meat / 3% fat, raw
beef, ground, 97% lean meat /3% fat, patty, cooked, pan-broiled
beef, ground, patties, frozen, cooked, broiled
beef, ground, unspecified fat content, cooked
beef, loin, bottom sirloin butt, tri-tip roast, separable lean only, trimmed to 0" fat, all grades, cooked, roasted
beef, loin, bottom sirloin butt, tri-tip steak, separable lean and fat, trimmed to 0" fat, all grades, cooked, broiled
beef, loin, tenderloin roast, boneless, separable lean and fat, trimmed to 0" fat, all grades, cooked, roasted
beef, loin, tenderloin roast, boneless, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, loin, tenderloin roast, boneless, separable lean and fat, trimmed to 0" fat, choice, cooked, roasted
beef, loin, tenderloin roast, boneless, separable lean and fat, trimmed to 0" fat, choice, raw
beef, loin, tenderloin roast, boneless, separable lean and fat, trimmed to 0" fat, select, cooked, roasted
beef, loin, tenderloin roast, boneless, separable lean and fat, trimmed to 0" fat, select, raw
beef, loin, tenderloin roast, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, roasted
beef, loin, tenderloin roast, boneless, separable lean only, trimmed to 0" fat, all grades, raw
beef, loin, tenderloin roast, boneless, separable lean only, trimmed to 0" fat, choice, cooked, roasted
beef, loin, tenderloin roast, boneless, separable lean only, trimmed to 0" fat, choice, raw
beef, loin, tenderloin roast, boneless, separable lean only, trimmed to 0" fat, select, raw
beef, loin, tenderloin roast, separable lean only, boneless, trimmed to 0" fat, select, cooked, roasted
beef, loin, tenderloin steak, boneless, separable lean and fat, trimmed to 0" fat, all grades, cooked, grilled
beef, loin, tenderloin steak, boneless, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, loin, tenderloin steak, boneless, separable lean and fat, trimmed to 0" fat, choice, cooked, grilled
beef, loin, tenderloin steak, boneless, separable lean and fat, trimmed to 0" fat, choice, raw
beef, loin, tenderloin steak, boneless, separable lean and fat, trimmed to 0" fat, select, cooked, grilled
beef, loin, tenderloin steak, boneless, separable lean and fat, trimmed to 0" fat, select, raw
beef, loin, tenderloin steak, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, grilled
beef, loin, tenderloin steak, boneless, separable lean only, trimmed to 0" fat, all grades, raw
beef, loin, tenderloin steak, boneless, separable lean only, trimmed to 0" fat, choice, cooked, grilled
beef, loin, tenderloin steak, boneless, separable lean only, trimmed to 0" fat, choice, raw
beef, loin, tenderloin steak, boneless, separable lean only, trimmed to 0" fat, select, cooked, grilled
beef, loin, tenderloin steak, boneless, separable lean only, trimmed to 0" fat, select, raw
beef, loin, top loin steak, boneless, lip off, separable lean and fat, trimmed to 0" fat, all grades, cooked, grilled
beef, loin, top loin steak, boneless, lip off, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, loin, top loin steak, boneless, lip off, separable lean and fat, trimmed to 0" fat, choice, cooked, grilled
beef, loin, top loin steak, boneless, lip off, separable lean and fat, trimmed to 0" fat, choice, raw
beef, loin, top loin steak, boneless, lip off, separable lean and fat, trimmed to 0" fat, select, cooked, grilled
beef, loin, top loin steak, boneless, lip off, separable lean and fat, trimmed to 0" fat, select, raw
beef, loin, top loin steak, boneless, lip off, separable lean only, trimmed to 0" fat, all grades, cooked, grilled
beef, loin, top loin steak, boneless, lip off, separable lean only, trimmed to 0" fat, all grades, raw
beef, loin, top loin steak, boneless, lip off, separable lean only, trimmed to 0" fat, choice, cooked, grilled
beef, loin, top loin steak, boneless, lip off, separable lean only, trimmed to 0" fat, choice, raw
beef, loin, top loin steak, boneless, lip off, separable lean only, trimmed to 0" fat, select, cooked, grilled
beef, loin, top loin steak, boneless, lip off, separable lean only, trimmed to 0" fat, select, raw
beef, loin, top loin steak, boneless, lip-on, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, grilled
beef, loin, top loin steak, boneless, lip-on, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, loin, top loin steak, boneless, lip-on, separable lean and fat, trimmed to 1/8" fat, choice, cooked, grilled
beef, loin, top loin steak, boneless, lip-on, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, loin, top loin steak, boneless, lip-on, separable lean and fat, trimmed to 1/8" fat, select, cooked, grilled
beef, loin, top loin steak, boneless, lip-on, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, loin, top loin steak, boneless, lip-on, separable lean only, trimmed to 1/8" fat, all grades, cooked, grilled
beef, loin, top loin steak, boneless, lip-on, separable lean only, trimmed to 1/8" fat, all grades, raw
beef, loin, top loin steak, boneless, lip-on, separable lean only, trimmed to 1/8" fat, choice, cooked, grilled
beef, loin, top loin steak, boneless, lip-on, separable lean only, trimmed to 1/8" fat, choice, raw
beef, loin, top loin steak, boneless, lip-on, separable lean only, trimmed to 1/8" fat, select, cooked, grilled
beef, loin, top loin steak, boneless, lip-on, separable lean only, trimmed to 1/8" fat, select, raw
beef, loin, top loin, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, grilled
beef, loin, top loin, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, loin, top loin, separable lean and fat, trimmed to 1/8" fat, select, cooked, grilled
beef, loin, top loin, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, loin, top sirloin cap steak, boneless, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, grilled
beef, loin, top sirloin cap steak, boneless, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, loin, top sirloin cap steak, boneless, separable lean and fat, trimmed to 1/8" fat, choice, cooked, grilled
beef, loin, top sirloin cap steak, boneless, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, loin, top sirloin cap steak, boneless, separable lean and fat, trimmed to 1/8" fat, select, cooked, grilled
beef, loin, top sirloin cap steak, boneless, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, loin, top sirloin cap steak, boneless, separable lean only, trimmed to 1/8" fat, all grades, cooked, grilled
beef, loin, top sirloin cap steak, boneless, separable lean only, trimmed to 1/8" fat, all grades, raw
beef, loin, top sirloin cap steak, boneless, separable lean only, trimmed to 1/8" fat, choice, cooked, grilled
beef, loin, top sirloin cap steak, boneless, separable lean only, trimmed to 1/8" fat, choice, raw
beef, loin, top sirloin cap steak, boneless, separable lean only, trimmed to 1/8" fat, select, cooked, grilled
beef, loin, top sirloin cap steak, boneless, separable lean only, trimmed to 1/8" fat, select, raw
beef, loin, top sirloin filet, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, grilled
beef, loin, top sirloin filet, boneless, separable lean only, trimmed to 0" fat, choice, cooked, grilled
beef, loin, top sirloin filet, boneless, separable lean only, trimmed to 0" fat, select, cooked, grilled
beef, loin, top sirloin petite roast, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, roasted
beef, loin, top sirloin petite roast, boneless, separable lean only, trimmed to 0" fat, choice, cooked, roasted
beef, loin, top sirloin petite roast, boneless, separable lean only, trimmed to 0" fat, select, cooked, roasted
beef, loin, top sirloin petite roast/filet, boneless, separable lean only, trimmed to 0" fat, all grades, raw
beef, loin, top sirloin petite roast/filet, boneless, separable lean only, trimmed to 0" fat, choice, raw
beef, loin, top sirloin petite roast/filet, boneless, separable lean only, trimmed to 0" fat, select, raw
beef, new zealand, imported, bolar blade, separable lean and fat, cooked, fast roasted
beef, new zealand, imported, bolar blade, separable lean and fat, raw
beef, new zealand, imported, bolar blade, separable lean only, cooked, fast roasted
beef, new zealand, imported, bolar blade, separable lean only, raw
beef, new zealand, imported, brisket navel end, separable lean and fat, cooked, braised
beef, new zealand, imported, brisket navel end, separable lean and fat, raw
beef, new zealand, imported, brisket navel end, separable lean only, cooked, braised
beef, new zealand, imported, brisket navel end, separable lean only, raw
beef, new zealand, imported, brisket point end, separable lean and fat, cooked, braised
beef, new zealand, imported, brisket point end, separable lean and fat, raw
beef, new zealand, imported, brisket point end, separable lean only, cooked, braised
beef, new zealand, imported, brisket point end, separable lean only, raw
beef, new zealand, imported, chuck eye roll, separable lean and fat, cooked, braised
beef, new zealand, imported, chuck eye roll, separable lean and fat, raw
beef, new zealand, imported, chuck eye roll, separable lean only, cooked, braised
beef, new zealand, imported, chuck eye roll, separable lean only, raw
beef, new zealand, imported, cube roll, separable lean and fat, cooked, fast roasted
beef, new zealand, imported, cube roll, separable lean and fat, raw
beef, new zealand, imported, cube roll, separable lean only, cooked, fast roasted
beef, new zealand, imported, cube roll, separable lean only, raw
beef, new zealand, imported, eye round, separable lean and fat, cooked, slow roasted
beef, new zealand, imported, eye round, separable lean and fat, raw
beef, new zealand, imported, eye round, separable lean only, cooked, slow roasted
beef, new zealand, imported, eye round, separable lean only, raw
beef, new zealand, imported, flank, separable lean and fat, cooked, braised
beef, new zealand, imported, flank, separable lean and fat, raw
beef, new zealand, imported, flank, separable lean only, cooked, braised
beef, new zealand, imported, flank, separable lean only, raw
beef, new zealand, imported, flat, separable lean and fat, cooked, braised
beef, new zealand, imported, flat, separable lean and fat, raw
beef, new zealand, imported, flat, separable lean only, cooked, braised
beef, new zealand, imported, flat, separable lean only, raw
beef, new zealand, imported, hind shin, separable lean and fat, cooked, braised
beef, new zealand, imported, hind shin, separable lean and fat, raw
beef, new zealand, imported, hind shin, separable lean only, cooked, braised
beef, new zealand, imported, hind shin, separable lean only, raw
beef, new zealand, imported, inside, raw
beef, new zealand, imported, intermuscular fat, cooked
beef, new zealand, imported, intermuscular fat, raw
beef, new zealand, imported, knuckle, cooked, fast fried
beef, new zealand, imported, manufacturing beef, cooked, boiled
beef, new zealand, imported, manufacturing beef, raw
beef, new zealand, imported, oyster blade, separable lean and fat, cooked, braised
beef, new zealand, imported, oyster blade, separable lean and fat, raw
beef, new zealand, imported, oyster blade, separable lean only, cooked, braised
beef, new zealand, imported, oyster blade, separable lean only, raw
beef, new zealand, imported, ribs prepared, cooked, fast roasted
beef, new zealand, imported, ribs prepared, raw
beef, new zealand, imported, rump centre, separable lean and fat, cooked, fast fried
beef, new zealand, imported, rump centre, separable lean and fat, raw
beef, new zealand, imported, rump centre, separable lean only, cooked, fast fried
beef, new zealand, imported, rump centre, separable lean only, raw
beef, new zealand, imported, striploin, separable lean and fat, cooked, fast fried
beef, new zealand, imported, striploin, separable lean and fat, raw
beef, new zealand, imported, striploin, separable lean only, cooked, fast fried
beef, new zealand, imported, striploin, separable lean only, raw
beef, new zealand, imported, subcutaneous fat, cooked
beef, new zealand, imported, subcutaneous fat, raw
beef, new zealand, imported, sweetbread, cooked, boiled
beef, new zealand, imported, sweetbread, raw
beef, new zealand, imported, tenderloin, separable lean and fat, cooked, fast fried
beef, new zealand, imported, tenderloin, separable lean and fat, raw
beef, new zealand, imported, tenderloin, separable lean only, cooked, fast fried
beef, new zealand, imported, tenderloin, separable lean only, raw
beef, new zealand, imported, variety meats and by-products liver, cooked, boiled
beef, new zealand, imported, variety meats and by-products, heart, cooked, boiled
beef, new zealand, imported, variety meats and by-products, heart, raw
beef, new zealand, imported, variety meats and by-products, kidney, cooked, boiled
beef, new zealand, imported, variety meats and by-products, kidney, raw
beef, new zealand, imported, variety meats and by-products, liver, raw
beef, new zealand, imported, variety meats and by-products, tongue, cooked, boiled
beef, new zealand, imported, variety meats and by-products, tongue, raw
beef, new zealand, imported, variety meats and by-products, tripe cooked, boiled
beef, new zealand, imported, variety meats and by-products, tripe uncooked, raw
beef, plate steak, boneless, inside skirt, separable lean and fat, trimmed to 0" fat, all grades, cooked, grilled
beef, plate steak, boneless, inside skirt, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, plate steak, boneless, inside skirt, separable lean and fat, trimmed to 0" fat, choice, cooked, grilled
beef, plate steak, boneless, inside skirt, separable lean and fat, trimmed to 0" fat, choice, raw
beef, plate steak, boneless, inside skirt, separable lean and fat, trimmed to 0" fat, select, cooked, grilled
beef, plate steak, boneless, inside skirt, separable lean and fat, trimmed to 0" fat, select, raw
beef, plate steak, boneless, inside skirt, separable lean only, trimmed to 0" fat, all grades, cooked, grilled
beef, plate steak, boneless, inside skirt, separable lean only, trimmed to 0" fat, all grades, raw
beef, plate steak, boneless, inside skirt, separable lean only, trimmed to 0" fat, choice, cooked, grilled
beef, plate steak, boneless, inside skirt, separable lean only, trimmed to 0" fat, choice, raw
beef, plate steak, boneless, inside skirt, separable lean only, trimmed to 0" fat, select, cooked, grilled
beef, plate steak, boneless, inside skirt, separable lean only, trimmed to 0" fat, select, raw
beef, plate steak, boneless, outside skirt, separable lean and fat, trimmed to 0" fat, all grades, cooked, grilled
beef, plate steak, boneless, outside skirt, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, plate steak, boneless, outside skirt, separable lean and fat, trimmed to 0" fat, choice, cooked, grilled
beef, plate steak, boneless, outside skirt, separable lean and fat, trimmed to 0" fat, choice, raw
beef, plate steak, boneless, outside skirt, separable lean and fat, trimmed to 0" fat, select, cooked, grilled
beef, plate steak, boneless, outside skirt, separable lean and fat, trimmed to 0" fat, select, raw
beef, plate steak, boneless, outside skirt, separable lean only, trimmed to 0" fat, all grades, cooked, grilled
beef, plate steak, boneless, outside skirt, separable lean only, trimmed to 0" fat, all grades, raw
beef, plate steak, boneless, outside skirt, separable lean only, trimmed to 0" fat, choice, cooked, grilled
beef, plate steak, boneless, outside skirt, separable lean only, trimmed to 0" fat, choice, raw
beef, plate steak, boneless, outside skirt, separable lean only, trimmed to 0" fat, select, cooked, grilled
beef, plate steak, boneless, outside skirt, separable lean only, trimmed to 0" fat, select, raw
beef, plate, inside skirt steak, separable lean and fat, trimmed to 0" fat, all grades, cooked, broiled
beef, plate, inside skirt steak, separable lean only, trimmed to 0" fat, all grades, cooked, broiled
beef, plate, outside skirt steak, separable lean and fat, trimmed to 0" fat, all grades, cooked, broiled
beef, plate, outside skirt steak, separable lean only, trimmed to 0" fat, all grades, cooked, broiled
beef, retail cuts, separable fat, cooked
beef, retail cuts, separable fat, raw
beef, rib eye roast, bone-in, lip-on, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, roasted
beef, rib eye roast, bone-in, lip-on, separable lean and fat, trimmed to 1/8" fat, choice, cooked, roasted
beef, rib eye roast, bone-in, lip-on, separable lean and fat, trimmed to 1/8" fat, select, cooked, roasted
beef, rib eye roast, bone-in, lip-on, separable lean only, trimmed to 1/8" fat, all grades, cooked, roasted
beef, rib eye roast, bone-in, lip-on, separable lean only, trimmed to 1/8" fat, choice, cooked, roasted
beef, rib eye roast, bone-in, lip-on, separable lean only, trimmed to 1/8" fat, select, cooked, roasted
beef, rib eye roast, boneless, lip-on, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, roasted
beef, rib eye roast, boneless, lip-on, separable lean and fat, trimmed to 1/8" fat, choice, cooked, roasted
beef, rib eye roast, boneless, lip-on, separable lean and fat, trimmed to 1/8" fat, select, cooked, roasted
beef, rib eye roast, boneless, lip-on, separable lean only, trimmed to 1/8" fat, all grades, cooked, roasted
beef, rib eye roast, boneless, lip-on, separable lean only, trimmed to 1/8" fat, choice, cooked, roasted
beef, rib eye roast, boneless, lip-on, separable lean only, trimmed to 1/8" fat, select, cooked, roasted
beef, rib eye steak, bone-in, lip-on, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, grilled
beef, rib eye steak, bone-in, lip-on, separable lean and fat, trimmed to 1/8" fat, choice, cooked, grilled
beef, rib eye steak, bone-in, lip-on, separable lean and fat, trimmed to 1/8" fat, select, cooked, grilled
beef, rib eye steak, bone-in, lip-on, separable lean only, trimmed to 1/8" fat, all grades, cooked, grilled
beef, rib eye steak, bone-in, lip-on, separable lean only, trimmed to 1/8" fat, choice, cooked, grilled
beef, rib eye steak, bone-in, lip-on, separable lean only, trimmed to 1/8" fat, select, cooked, grilled
beef, rib eye steak, boneless, lip off, separable lean and fat, trimmed to 0" fat, all grades, cooked, grilled
beef, rib eye steak, boneless, lip off, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, rib eye steak, boneless, lip off, separable lean and fat, trimmed to 0" fat, choice, cooked, grilled
beef, rib eye steak, boneless, lip off, separable lean and fat, trimmed to 0" fat, choice, raw
beef, rib eye steak, boneless, lip off, separable lean and fat, trimmed to 0" fat, select, cooked, grilled
beef, rib eye steak, boneless, lip off, separable lean and fat, trimmed to 0" fat, select, raw
beef, rib eye steak, boneless, lip off, separable lean only, trimmed to 0" fat, all grades, cooked, grilled
beef, rib eye steak, boneless, lip off, separable lean only, trimmed to 0" fat, all grades, raw
beef, rib eye steak, boneless, lip off, separable lean only, trimmed to 0" fat, choice, cooked, grilled
beef, rib eye steak, boneless, lip off, separable lean only, trimmed to 0" fat, choice, raw
beef, rib eye steak, boneless, lip off, separable lean only, trimmed to 0" fat, select, cooked, grilled
beef, rib eye steak, boneless, lip off, separable lean only, trimmed to 0" fat, select, raw
beef, rib eye steak, boneless, lip-on, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, grilled
beef, rib eye steak, boneless, lip-on, separable lean and fat, trimmed to 1/8" fat, choice, cooked, grilled
beef, rib eye steak, boneless, lip-on, separable lean and fat, trimmed to 1/8" fat, select, cooked, grilled
beef, rib eye steak, boneless, lip-on, separable lean only, trimmed to 1/8" fat, all grades, cooked, grilled
beef, rib eye steak, boneless, lip-on, separable lean only, trimmed to 1/8" fat, choice, cooked, grilled
beef, rib eye steak, boneless, lip-on, separable lean only, trimmed to 1/8" fat, select, cooked, grilled
beef, rib eye steak/roast, bone-in, lip-on, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, rib eye steak/roast, bone-in, lip-on, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, rib eye steak/roast, bone-in, lip-on, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, rib eye steak/roast, bone-in, lip-on, separable lean only, trimmed to 1/8" fat, all grades, raw
beef, rib eye steak/roast, bone-in, lip-on, separable lean only, trimmed to 1/8" fat, choice, raw
beef, rib eye steak/roast, bone-in, lip-on, separable lean only, trimmed to 1/8" fat, select, raw
beef, rib eye steak/roast, boneless, lip-on, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, rib eye steak/roast, boneless, lip-on, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, rib eye steak/roast, boneless, lip-on, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, rib eye steak/roast, boneless, lip-on, separable lean only, trimmed to 1/8" fat, all grades, raw
beef, rib eye steak/roast, boneless, lip-on, separable lean only, trimmed to 1/8" fat, choice, raw
beef, rib eye steak/roast, boneless, lip-on, separable lean only, trimmed to 1/8" fat, select, raw
beef, rib eye, small end (ribs 10-12), separable lean and fat, trimmed to 0" fat, all grades, cooked, broiled
beef, rib eye, small end (ribs 10-12), separable lean and fat, trimmed to 0" fat, select, cooked, broiled
beef, rib eye, small end (ribs 10-12), separable lean only, trimmed to 0" fat, select, raw
beef, rib, back ribs, bone-in, separable lean and fat, trimmed to 0" fat, all grades, cooked, braised
beef, rib, back ribs, bone-in, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, rib, back ribs, bone-in, separable lean and fat, trimmed to 0" fat, choice, cooked, braised
beef, rib, back ribs, bone-in, separable lean and fat, trimmed to 0" fat, choice, raw
beef, rib, back ribs, bone-in, separable lean and fat, trimmed to 0" fat, select, cooked, braised
beef, rib, back ribs, bone-in, separable lean and fat, trimmed to 0" fat, select, raw
beef, rib, back ribs, bone-in, separable lean only, trimmed to 0" fat, all grades, cooked, braised
beef, rib, back ribs, bone-in, separable lean only, trimmed to 0" fat, all grades, raw
beef, rib, back ribs, bone-in, separable lean only, trimmed to 0" fat, choice, cooked, braised
beef, rib, back ribs, bone-in, separable lean only, trimmed to 0" fat, choice, raw
beef, rib, back ribs, bone-in, separable lean only, trimmed to 0" fat, select, cooked, braised
beef, rib, back ribs, bone-in, separable lean only, trimmed to 0" fat, select, raw
beef, rib, eye, small end (ribs 10- 12) separable lean only, trimmed to 0" fat, select, cooked, broiled
beef, rib, eye, small end (ribs 10-12), separable lean and fat, trimmed to 0" fat, choice, cooked, broiled
beef, rib, eye, small end (ribs 10-12), separable lean and fat, trimmed to 0" fat, choice, raw
beef, rib, eye, small end (ribs 10-12), separable lean only, trimmed to 0" fat, choice, cooked, broiled
beef, rib, eye, small end (ribs 10-12), separable lean only, trimmed to 0" fat, choice, raw
beef, rib, large end (ribs 6-9), separable lean and fat, trimmed to 0" fat, choice, cooked, roasted
beef, rib, large end (ribs 6-9), separable lean and fat, trimmed to 0" fat, select, cooked, roasted
beef, rib, large end (ribs 6-9), separable lean and fat, trimmed to 1/8" fat, all grades, cooked, broiled
beef, rib, large end (ribs 6-9), separable lean and fat, trimmed to 1/8" fat, all grades, cooked, roasted
beef, rib, large end (ribs 6-9), separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, rib, large end (ribs 6-9), separable lean and fat, trimmed to 1/8" fat, choice, cooked, broiled
beef, rib, large end (ribs 6-9), separable lean and fat, trimmed to 1/8" fat, choice, cooked, roasted
beef, rib, large end (ribs 6-9), separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, rib, large end (ribs 6-9), separable lean and fat, trimmed to 1/8" fat, prime, cooked, broiled
beef, rib, large end (ribs 6-9), separable lean and fat, trimmed to 1/8" fat, prime, cooked, roasted
beef, rib, large end (ribs 6-9), separable lean and fat, trimmed to 1/8" fat, prime, raw
beef, rib, large end (ribs 6-9), separable lean and fat, trimmed to 1/8" fat, select, cooked, broiled
beef, rib, large end (ribs 6-9), separable lean and fat, trimmed to 1/8" fat, select, cooked, roasted
beef, rib, large end (ribs 6-9), separable lean and fat, trimmed to 1/8" fat, select, raw
beef, rib, large end (ribs 6-9), separable lean only, trimmed to 0" fat, all grades, cooked, roasted
beef, rib, large end (ribs 6-9), separable lean only, trimmed to 0" fat, choice, cooked, roasted
beef, rib, large end (ribs 6-9), separable lean only, trimmed to 0" fat, select, cooked, roasted
beef, rib, shortribs, separable lean and fat, choice, cooked, braised
beef, rib, shortribs, separable lean and fat, choice, raw
beef, rib, shortribs, separable lean only, choice, cooked, braised
beef, rib, shortribs, separable lean only, choice, raw
beef, rib, small end (ribs 10-12), separable lean and fat, trimmed to 0" fat, all grades, cooked, broiled
beef, rib, small end (ribs 10-12), separable lean and fat, trimmed to 0" fat, choice, cooked, broiled
beef, rib, small end (ribs 10-12), separable lean and fat, trimmed to 0" fat, select, cooked, broiled
beef, rib, small end (ribs 10-12), separable lean and fat, trimmed to 1/8" fat, all grades, cooked, broiled
beef, rib, small end (ribs 10-12), separable lean and fat, trimmed to 1/8" fat, all grades, cooked, roasted
beef, rib, small end (ribs 10-12), separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, rib, small end (ribs 10-12), separable lean and fat, trimmed to 1/8" fat, choice, cooked, broiled
beef, rib, small end (ribs 10-12), separable lean and fat, trimmed to 1/8" fat, choice, cooked, roasted
beef, rib, small end (ribs 10-12), separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, rib, small end (ribs 10-12), separable lean and fat, trimmed to 1/8" fat, prime, cooked, broiled
beef, rib, small end (ribs 10-12), separable lean and fat, trimmed to 1/8" fat, prime, cooked, roasted
beef, rib, small end (ribs 10-12), separable lean and fat, trimmed to 1/8" fat, prime, raw
beef, rib, small end (ribs 10-12), separable lean and fat, trimmed to 1/8" fat, select, cooked, broiled
beef, rib, small end (ribs 10-12), separable lean and fat, trimmed to 1/8" fat, select, cooked, roasted
beef, rib, small end (ribs 10-12), separable lean and fat, trimmed to 1/8" fat, select, raw
beef, rib, small end (ribs 10-12), separable lean only, trimmed to 0" fat, all grades, cooked, broiled
beef, rib, small end (ribs 10-12), separable lean only, trimmed to 0" fat, choice, cooked, broiled
beef, rib, small end (ribs 10-12), separable lean only, trimmed to 0" fat, select, cooked, broiled
beef, rib, small end (ribs 10-12), separable lean only, trimmed to 1/8" fat, all grades, cooked, broiled
beef, rib, small end (ribs 10-12), separable lean only, trimmed to 1/8" fat, all grades, raw
beef, rib, small end (ribs 10-12), separable lean only, trimmed to 1/8" fat, choice, raw
beef, rib, small end (ribs 10-12), separable lean only, trimmed to 1/8" fat, select, cooked, broiled
beef, rib, small end (ribs 10-12), separable lean only, trimmed to 1/8" fat, select, raw
beef, rib, small end (ribs 10-12), separable lean only, trimmed to 1/8"fat, choice, cooked, broiled
beef, rib, whole (ribs 6-12), separable lean and fat, trimmed to 1/8" fat, all grades, cooked, broiled
beef, rib, whole (ribs 6-12), separable lean and fat, trimmed to 1/8" fat, all grades, cooked, roasted
beef, rib, whole (ribs 6-12), separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, rib, whole (ribs 6-12), separable lean and fat, trimmed to 1/8" fat, choice, cooked, broiled
beef, rib, whole (ribs 6-12), separable lean and fat, trimmed to 1/8" fat, choice, cooked, roasted
beef, rib, whole (ribs 6-12), separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, rib, whole (ribs 6-12), separable lean and fat, trimmed to 1/8" fat, prime, cooked, broiled
beef, rib, whole (ribs 6-12), separable lean and fat, trimmed to 1/8" fat, prime, cooked, roasted
beef, rib, whole (ribs 6-12), separable lean and fat, trimmed to 1/8" fat, prime, raw
beef, rib, whole (ribs 6-12), separable lean and fat, trimmed to 1/8" fat, select, cooked, broiled
beef, rib, whole (ribs 6-12), separable lean and fat, trimmed to 1/8" fat, select, cooked, roasted
beef, rib, whole (ribs 6-12), separable lean and fat, trimmed to 1/8" fat, select, raw
beef, ribeye  petite roast/filet, boneless, separable lean only, trimmed to 0" fat, all grades, raw
beef, ribeye  petite roast/filet, boneless, separable lean only, trimmed to 0" fat, choice, raw
beef, ribeye  petite roast/filet, boneless, separable lean only, trimmed to 0" fat, select, raw
beef, ribeye cap steak, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, grilled
beef, ribeye cap steak, boneless, separable lean only, trimmed to 0" fat, all grades, raw
beef, ribeye cap steak, boneless, separable lean only, trimmed to 0" fat, choice, cooked, grilled
beef, ribeye cap steak, boneless, separable lean only, trimmed to 0" fat, choice, raw
beef, ribeye cap steak, boneless, separable lean only, trimmed to 0" fat, select, cooked, grilled
beef, ribeye cap steak, boneless, separable lean only, trimmed to 0" fat, select, raw
beef, ribeye filet, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, grilled
beef, ribeye filet, boneless, separable lean only, trimmed to 0" fat, choice, cooked, grilled
beef, ribeye filet, boneless, separable lean only, trimmed to 0" fat, select, cooked, grilled
beef, ribeye petite roast, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, roasted
beef, ribeye petite roast, boneless, separable lean only, trimmed to 0" fat, choice, cooked, roasted
beef, ribeye petite roast, boneless, separable lean only, trimmed to 0" fat, select, cooked, roasted
beef, round, bottom round , roast, separable lean only, trimmed to 1/8" fat, select, cooked, roasted
beef, round, bottom round roast, separable lean only, trimmed to 0" fat, select, cooked, roasted
beef, round, bottom round, roast, separable lean and fat, trimmed to 0" fat, all grades, cooked, roasted
beef, round, bottom round, roast, separable lean and fat, trimmed to 0" fat, choice, cooked, roasted
beef, round, bottom round, roast, separable lean and fat, trimmed to 0" fat, select, cooked, roasted
beef, round, bottom round, roast, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, roasted
beef, round, bottom round, roast, separable lean and fat, trimmed to 1/8" fat, choice, cooked, roasted
beef, round, bottom round, roast, separable lean and fat, trimmed to 1/8" fat, select, cooked, roasted
beef, round, bottom round, roast, separable lean only, trimmed to 0" fat, all grades, cooked, roasted
beef, round, bottom round, roast, separable lean only, trimmed to 0" fat, choice, cooked, roasted
beef, round, bottom round, roast, separable lean only, trimmed to 1/8" fat, all grades, cooked
beef, round, bottom round, roast, separable lean only, trimmed to 1/8" fat, all grades, raw
beef, round, bottom round, roast, separable lean only, trimmed to 1/8" fat, choice, cooked, roasted
beef, round, bottom round, roast, separable lean only, trimmed to 1/8" fat, choice, raw
beef, round, bottom round, roast, separable lean only, trimmed to 1/8" fat, select, raw
beef, round, bottom round, steak, separable lean and fat, trimmed to 0" fat, all grades, cooked, braised
beef, round, bottom round, steak, separable lean and fat, trimmed to 0" fat, choice, cooked, braised
beef, round, bottom round, steak, separable lean and fat, trimmed to 0" fat, select, cooked, braised
beef, round, bottom round, steak, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, braised
beef, round, bottom round, steak, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, round, bottom round, steak, separable lean and fat, trimmed to 1/8" fat, choice, cooked, braised
beef, round, bottom round, steak, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, round, bottom round, steak, separable lean and fat, trimmed to 1/8" fat, select, cooked, braised
beef, round, bottom round, steak, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, round, bottom round, steak, separable lean only, trimmed to 0" fat, all grades, cooked, braised
beef, round, bottom round, steak, separable lean only, trimmed to 0" fat, choice, cooked, braised
beef, round, bottom round, steak, separable lean only, trimmed to 0" fat, select, cooked, braised
beef, round, bottom round, steak, separable lean only, trimmed to 1/8" fat, all grades, cooked, braised
beef, round, bottom round, steak, separable lean only, trimmed to 1/8" fat, choice, cooked, braised
beef, round, bottom round, steak, separable lean only, trimmed to 1/8" fat, select, cooked, braised
beef, round, eye of round roast, boneless, separable lean and fat, trimmed to 0" fat, all grades, cooked, roasted
beef, round, eye of round roast, boneless, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, round, eye of round roast, boneless, separable lean and fat, trimmed to 0" fat, choice, cooked, roasted
beef, round, eye of round roast, boneless, separable lean and fat, trimmed to 0" fat, choice, raw
beef, round, eye of round roast, boneless, separable lean and fat, trimmed to 0" fat, select, cooked, roasted
beef, round, eye of round roast, boneless, separable lean and fat, trimmed to 0" fat, select, raw
beef, round, eye of round roast, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, roasted
beef, round, eye of round roast, boneless, separable lean only, trimmed to 0" fat, all grades, raw
beef, round, eye of round roast, boneless, separable lean only, trimmed to 0" fat, choice, cooked, roasted
beef, round, eye of round roast, boneless, separable lean only, trimmed to 0" fat, choice, raw
beef, round, eye of round roast, boneless, separable lean only, trimmed to 0" fat, select, cooked, roasted
beef, round, eye of round roast, boneless, separable lean only, trimmed to 0" fat, select, raw
beef, round, eye of round steak, boneless separable lean and fat, trimmed to 0" fat, choice, raw
beef, round, eye of round steak, boneless, separable lean and fat, trimmed to 0" fat, all grades, cooked, grilled
beef, round, eye of round steak, boneless, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, round, eye of round steak, boneless, separable lean and fat, trimmed to 0" fat, choice, cooked, grilled
beef, round, eye of round steak, boneless, separable lean and fat, trimmed to 0" fat, select, cooked, grilled
beef, round, eye of round steak, boneless, separable lean and fat, trimmed to 0" fat, select, raw
beef, round, eye of round steak, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, grilled
beef, round, eye of round steak, boneless, separable lean only, trimmed to 0" fat, all grades, raw
beef, round, eye of round steak, boneless, separable lean only, trimmed to 0" fat, choice, cooked, grilled
beef, round, eye of round steak, boneless, separable lean only, trimmed to 0" fat, choice, raw
beef, round, eye of round steak, boneless, separable lean only, trimmed to 0" fat, select, cooked, grilled
beef, round, eye of round steak, boneless, separable lean only, trimmed to 0" fat, select, raw
beef, round, eye of round, roast, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, roasted
beef, round, eye of round, roast, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, round, eye of round, roast, separable lean and fat, trimmed to 1/8" fat, choice, cooked, roasted
beef, round, eye of round, roast, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, round, eye of round, roast, separable lean and fat, trimmed to 1/8" fat, select, cooked, roasted
beef, round, eye of round, roast, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, round, eye of round, roast, separable lean only, trimmed to 1/8" fat, all grades, cooked, roasted
beef, round, eye of round, roast, separable lean only, trimmed to 1/8" fat, all grades, raw
beef, round, eye of round, roast, separable lean only, trimmed to 1/8" fat, choice, cooked, roasted
beef, round, eye of round, roast, separable lean only, trimmed to 1/8" fat, choice, raw
beef, round, eye of round, roast, separable lean only, trimmed to 1/8" fat, select, cooked, roasted
beef, round, eye of round, roast, separable lean only, trimmed to 1/8" fat, select, raw
beef, round, full cut, separable lean and fat, trimmed to 1/8" fat, choice, cooked, broiled
beef, round, full cut, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, round, full cut, separable lean and fat, trimmed to 1/8" fat, select, cooked, broiled
beef, round, full cut, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, round, full cut, separable lean only, trimmed to 1/4" fat, choice, cooked, broiled
beef, round, full cut, separable lean only, trimmed to 1/4" fat, select, cooked, broiled
beef, round, knuckle, tip center, steak, separable lean and fat, trimmed to 0" fat, all grades, cooked, grilled
beef, round, knuckle, tip center, steak, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, round, knuckle, tip center, steak, separable lean and fat, trimmed to 0" fat, choice, cooked, grilled
beef, round, knuckle, tip center, steak, separable lean and fat, trimmed to 0" fat, choice, raw
beef, round, knuckle, tip center, steak, separable lean and fat, trimmed to 0" fat, select, cooked, grilled
beef, round, knuckle, tip center, steak, separable lean and fat, trimmed to 0" fat, select, raw
beef, round, knuckle, tip side, steak, separable lean and fat , trimmed to 0" fat, select, raw
beef, round, knuckle, tip side, steak, separable lean and fat, trimmed to 0" fat, all grades, cooked, grilled
beef, round, knuckle, tip side, steak, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, round, knuckle, tip side, steak, separable lean and fat, trimmed to 0" fat, choice, cooked, grilled
beef, round, knuckle, tip side, steak, separable lean and fat, trimmed to 0" fat, choice, raw
beef, round, knuckle, tip side, steak, separable lean and fat, trimmed to 0" fat, select, cooked, grilled
beef, round, outside round, bottom round, steak, separable lean and fat, trimmed to 0" fat, all grades, cooked, grilled
beef, round, outside round, bottom round, steak, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, round, outside round, bottom round, steak, separable lean and fat, trimmed to 0" fat, choice, cooked, grilled
beef, round, outside round, bottom round, steak, separable lean and fat, trimmed to 0" fat, choice, raw
beef, round, outside round, bottom round, steak, separable lean and fat, trimmed to 0" fat, select, cooked, grilled
beef, round, outside round, bottom round, steak, separable lean and fat, trimmed to 0" fat, select, raw
beef, round, tip round, roast, separable lean and fat, trimmed to 0" fat, all grades, cooked, roasted
beef, round, tip round, roast, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, round, tip round, roast, separable lean and fat, trimmed to 0" fat, choice, cooked, roasted
beef, round, tip round, roast, separable lean and fat, trimmed to 0" fat, choice, raw
beef, round, tip round, roast, separable lean and fat, trimmed to 0" fat, select, cooked, roasted
beef, round, tip round, roast, separable lean and fat, trimmed to 0" fat, select, raw
beef, round, tip round, roast, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, roasted
beef, round, tip round, roast, separable lean and fat, trimmed to 1/8" fat, choice, cooked, roasted
beef, round, tip round, roast, separable lean and fat, trimmed to 1/8" fat, select, cooked, roasted
beef, round, tip round, roast, separable lean only, trimmed to 0" fat, all grades, cooked, roasted
beef, round, tip round, roast, separable lean only, trimmed to 0" fat, all grades, raw
beef, round, tip round, roast, separable lean only, trimmed to 0" fat, choice, cooked, roasted
beef, round, tip round, roast, separable lean only, trimmed to 0" fat, choice, raw
beef, round, tip round, roast, separable lean only, trimmed to 0" fat, select, cooked, roasted
beef, round, tip round, roast, separable lean only, trimmed to 0" fat, select, raw
beef, round, tip round, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, round, tip round, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, round, tip round, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, round, top round roast, boneless, separable lean and fat, trimmed to 0" fat, all grades, cooked, roasted
beef, round, top round roast, boneless, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, round, top round roast, boneless, separable lean and fat, trimmed to 0" fat, choice, cooked, roasted
beef, round, top round roast, boneless, separable lean and fat, trimmed to 0" fat, choice, raw
beef, round, top round roast, boneless, separable lean and fat, trimmed to 0" fat, select, cooked, roasted
beef, round, top round roast, boneless, separable lean and fat, trimmed to 0" fat, select, raw
beef, round, top round roast, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, roasted
beef, round, top round roast, boneless, separable lean only, trimmed to 0" fat, all grades, raw
beef, round, top round roast, boneless, separable lean only, trimmed to 0" fat, choice, cooked, roasted
beef, round, top round roast, boneless, separable lean only, trimmed to 0" fat, choice, raw
beef, round, top round roast, boneless, separable lean only, trimmed to 0" fat, select, cooked, roasted
beef, round, top round roast, boneless, separable lean only, trimmed to 0" fat, select, raw
beef, round, top round steak, boneless, separable lean and fat, trimmed to 0" fat, all grades, cooked, grilled
beef, round, top round steak, boneless, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, round, top round steak, boneless, separable lean and fat, trimmed to 0" fat, choice, cooked, grilled
beef, round, top round steak, boneless, separable lean and fat, trimmed to 0" fat, choice, raw
beef, round, top round steak, boneless, separable lean and fat, trimmed to 0" fat, select, cooked, grilled
beef, round, top round steak, boneless, separable lean and fat, trimmed to 0" fat, select, raw
beef, round, top round steak, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, grilled
beef, round, top round steak, boneless, separable lean only, trimmed to 0" fat, all grades, raw
beef, round, top round steak, boneless, separable lean only, trimmed to 0" fat, choice, cooked, grilled
beef, round, top round steak, boneless, separable lean only, trimmed to 0" fat, choice, raw
beef, round, top round steak, boneless, separable lean only, trimmed to 0" fat, select, cooked, grilled
beef, round, top round steak, boneless, separable lean only, trimmed to 0" fat, select, raw
beef, round, top round steak, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, broiled
beef, round, top round, separable lean and fat, trimmed to 0" fat, all grades, cooked, braised
beef, round, top round, separable lean and fat, trimmed to 0" fat, choice, cooked, braised
beef, round, top round, separable lean and fat, trimmed to 0" fat, select, cooked, braised
beef, round, top round, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, braised
beef, round, top round, separable lean and fat, trimmed to 1/8" fat, choice, cooked, braised
beef, round, top round, separable lean and fat, trimmed to 1/8" fat, choice, cooked, pan-fried
beef, round, top round, separable lean and fat, trimmed to 1/8" fat, prime, raw
beef, round, top round, separable lean and fat, trimmed to 1/8" fat, select, cooked, braised
beef, round, top round, separable lean only, trimmed to 0" fat, choice, cooked, braised
beef, round, top round, separable lean only, trimmed to 0" fat, select, cooked, braised
beef, round, top round, separable lean only, trimmed to 1/8" fat, choice, cooked, pan-fried
beef, round, top round, steak, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, round, top round, steak, separable lean and fat, trimmed to 1/8" fat, choice, cooked, broiled
beef, round, top round, steak, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, round, top round, steak, separable lean and fat, trimmed to 1/8" fat, prime, cooked, broiled
beef, round, top round, steak, separable lean and fat, trimmed to 1/8" fat, select, cooked, broiled
beef, round, top round, steak, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, round, top round, steak, separable lean only, trimmed to 1/8" fat, all grades, cooked, broiled
beef, round, top round, steak, separable lean only, trimmed to 1/8" fat, all grades, raw
beef, round, top round, steak, separable lean only, trimmed to 1/8" fat, choice, cooked, broiled
beef, round, top round, steak, separable lean only, trimmed to 1/8" fat, choice, raw
beef, round, top round, steak, separable lean only, trimmed to 1/8" fat, select, cooked, broiled
beef, round, top round, steak, separable lean only, trimmed to 1/8" fat, select, raw
beef, sandwich steaks, flaked, chopped, formed and thinly sliced, raw
beef, shank crosscuts, separable lean only, trimmed to 1/4" fat, choice, cooked, simmered
beef, shank crosscuts, separable lean only, trimmed to 1/4" fat, choice, raw
beef, short loin, porterhouse steak, separable lean and fat, trimmed to 0" fat, all grades, cooked, broiled
beef, short loin, porterhouse steak, separable lean and fat, trimmed to 0" fat, usda choice, cooked, broiled
beef, short loin, porterhouse steak, separable lean and fat, trimmed to 0" fat, usda select, cooked, broiled
beef, short loin, porterhouse steak, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, grilled
beef, short loin, porterhouse steak, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, short loin, porterhouse steak, separable lean and fat, trimmed to 1/8" fat, choice, cooked, grilled
beef, short loin, porterhouse steak, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, short loin, porterhouse steak, separable lean and fat, trimmed to 1/8" fat, select, cooked, grilled
beef, short loin, porterhouse steak, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, short loin, porterhouse steak, separable lean only,  trimmed to 1/8" fat, all grades, cooked, grilled
beef, short loin, porterhouse steak, separable lean only, trimmed to 0" fat, all grades, cooked, broiled
beef, short loin, porterhouse steak, separable lean only, trimmed to 0" fat, choice, cooked, broiled
beef, short loin, porterhouse steak, separable lean only, trimmed to 0" fat, select, cooked, broiled
beef, short loin, porterhouse steak, separable lean only, trimmed to 1/8" fat, all grades, raw
beef, short loin, porterhouse steak, separable lean only, trimmed to 1/8" fat, choice, cooked, grilled
beef, short loin, porterhouse steak, separable lean only, trimmed to 1/8" fat, choice, raw
beef, short loin, porterhouse steak, separable lean only, trimmed to 1/8" fat, select, cooked, grilled
beef, short loin, porterhouse steak, separable lean only, trimmed to 1/8" fat, select, raw
beef, short loin, t-bone steak, bone-in, separable lean only, trimmed to 1/8" fat, all grades, cooked, grilled
beef, short loin, t-bone steak, bone-in, separable lean only, trimmed to 1/8" fat, all grades, raw
beef, short loin, t-bone steak, bone-in, separable lean only, trimmed to 1/8" fat, choice, cooked, grilled
beef, short loin, t-bone steak, bone-in, separable lean only, trimmed to 1/8" fat, choice, raw
beef, short loin, t-bone steak, bone-in, separable lean only, trimmed to 1/8" fat, select, cooked, grilled
beef, short loin, t-bone steak, bone-in, separable lean only, trimmed to 1/8" fat, select, raw
beef, short loin, t-bone steak, separable lean and fat, trimmed to 0" fat, all grades, cooked, broiled
beef, short loin, t-bone steak, separable lean and fat, trimmed to 0" fat, usda choice, cooked, broiled
beef, short loin, t-bone steak, separable lean and fat, trimmed to 0" fat, usda select, cooked, broiled
beef, short loin, t-bone steak, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, grilled
beef, short loin, t-bone steak, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, short loin, t-bone steak, separable lean and fat, trimmed to 1/8" fat, choice, cooked, grilled
beef, short loin, t-bone steak, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, short loin, t-bone steak, separable lean and fat, trimmed to 1/8" fat, select, cooked, grilled
beef, short loin, t-bone steak, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, short loin, t-bone steak, separable lean only, trimmed to 0" fat, choice, cooked, broiled
beef, short loin, t-bone steak, separable lean only, trimmed to 0" fat, select, cooked, broiled
beef, short loin, top loin steak, separable lean only, trimmed to 1/8" fat, all grades, raw
beef, short loin, top loin, separable lean and fat, trimmed to 1/8" fat, prime, cooked, broiled
beef, short loin, top loin, steak, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, short loin, top loin, steak, separable lean and fat, trimmed to 1/8" fat, choice, cooked, grilled
beef, short loin, top loin, steak, separable lean and fat, trimmed to 1/8" fat, prime, raw
beef, short loin, top loin, steak, separable lean only, trimmed to 1/8" fat, all grades, cooked, broiled
beef, short loin, top loin, steak, separable lean only, trimmed to 1/8" fat, choice, cooked, broiled
beef, short loin, top loin, steak, separable lean only, trimmed to 1/8" fat, choice, raw
beef, short loin, top loin, steak, separable lean only, trimmed to 1/8" fat, select, cooked, grilled
beef, short loin, top loin, steak, separable lean only, trimmed to 1/8" fat, select, raw
beef, shoulder pot roast or steak, boneless, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, shoulder pot roast or steak, boneless, separable lean and fat, trimmed to 0" fat, choice, raw
beef, shoulder pot roast or steak, boneless, separable lean and fat, trimmed to 0" fat, select, raw
beef, shoulder pot roast or steak, boneless, separable lean only, trimmed to 0" fat, all grades, raw
beef, shoulder pot roast or steak, boneless, separable lean only, trimmed to 0" fat, choice, raw
beef, shoulder pot roast or steak, boneless, separable lean only, trimmed to 0" fat, select, raw
beef, shoulder pot roast, boneless, separable lean and fat, trimmed to 0" fat, all grades, cooked, braised
beef, shoulder pot roast, boneless, separable lean and fat, trimmed to 0" fat, choice, cooked, braised
beef, shoulder pot roast, boneless, separable lean and fat, trimmed to 0" fat, select, cooked, braised
beef, shoulder pot roast, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, braised
beef, shoulder pot roast, boneless, separable lean only, trimmed to 0" fat, choice, cooked, braised
beef, shoulder pot roast, boneless, separable lean only, trimmed to 0" fat, select, cooked, braised
beef, shoulder steak, boneless, separable lean and fat, trimmed to 0" fat, all grades, cooked, grilled
beef, shoulder steak, boneless, separable lean and fat, trimmed to 0" fat, choice, cooked, grilled
beef, shoulder steak, boneless, separable lean and fat, trimmed to 0" fat, select, cooked, grilled
beef, shoulder steak, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, grilled
beef, shoulder steak, boneless, separable lean only, trimmed to 0" fat, choice, cooked, grilled
beef, shoulder steak, boneless, separable lean only, trimmed to 0" fat, select, cooked, grilled
beef, shoulder top blade steak, boneless, separable lean and fat, trimmed to 0" fat, all grades, cooked, grilled
beef, shoulder top blade steak, boneless, separable lean and fat, trimmed to 0" fat, all grades, raw
beef, shoulder top blade steak, boneless, separable lean and fat, trimmed to 0" fat, choice, cooked, grilled
beef, shoulder top blade steak, boneless, separable lean and fat, trimmed to 0" fat, choice, raw
beef, shoulder top blade steak, boneless, separable lean and fat, trimmed to 0" fat, select, cooked, grilled
beef, shoulder top blade steak, boneless, separable lean and fat, trimmed to 0" fat, select, raw
beef, shoulder top blade steak, boneless, separable lean only, trimmed to 0" fat, all grades, cooked, grilled
beef, shoulder top blade steak, boneless, separable lean only, trimmed to 0" fat, all grades, raw
beef, shoulder top blade steak, boneless, separable lean only, trimmed to 0" fat, choice, cooked, grilled
beef, shoulder top blade steak, boneless, separable lean only, trimmed to 0" fat, choice, raw
beef, shoulder top blade steak, boneless, separable lean only, trimmed to 0" fat, select, cooked, grilled
beef, shoulder top blade steak, boneless, separable lean only, trimmed to 0" fat, select, raw
beef, tenderloin, roast, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, roasted
beef, tenderloin, roast, separable lean and fat, trimmed to 1/8" fat, choice, cooked, roasted
beef, tenderloin, roast, separable lean and fat, trimmed to 1/8" fat, prime, cooked, roasted
beef, tenderloin, roast, separable lean and fat, trimmed to 1/8" fat, select, cooked, roasted
beef, tenderloin, separable lean and fat, trimmed to 1/8" fat, prime, raw
beef, tenderloin, steak, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, broiled
beef, tenderloin, steak, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, tenderloin, steak, separable lean and fat, trimmed to 1/8" fat, choice, cooked, broiled
beef, tenderloin, steak, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, tenderloin, steak, separable lean and fat, trimmed to 1/8" fat, prime, cooked, broiled
beef, tenderloin, steak, separable lean and fat, trimmed to 1/8" fat, select, cooked, broiled
beef, tenderloin, steak, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, tenderloin, steak, separable lean only, trimmed to 1/8" fat, all grades, cooked, broiled
beef, tenderloin, steak, separable lean only, trimmed to 1/8" fat, all grades, raw
beef, tenderloin, steak, separable lean only, trimmed to 1/8" fat, choice, cooked, broiled
beef, tenderloin, steak, separable lean only, trimmed to 1/8" fat, choice, raw
beef, tenderloin, steak, separable lean only, trimmed to 1/8" fat, select, cooked, broiled
beef, tenderloin, steak, separable lean only, trimmed to 1/8" fat, select, raw
beef, top loin filet, boneless, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, grilled
beef, top loin filet, boneless, separable lean and fat, trimmed to 1/8" fat, choice, cooked, grilled
beef, top loin filet, boneless, separable lean and fat, trimmed to 1/8" fat, select, cooked, grilled
beef, top loin filet, boneless, separable lean only, trimmed to 1/8" fat, all grades, cooked, grilled
beef, top loin filet, boneless, separable lean only, trimmed to 1/8" fat, choice, cooked, grilled
beef, top loin filet, boneless, separable lean only, trimmed to 1/8" fat, select, cooked, grilled
beef, top loin petite roast, boneless, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, roasted
beef, top loin petite roast, boneless, separable lean and fat, trimmed to 1/8" fat, choice, cooked, roasted
beef, top loin petite roast, boneless, separable lean and fat, trimmed to 1/8" fat, select, cooked, roasted
beef, top loin petite roast, boneless, separable lean only, trimmed to 1/8" fat, all grades, cooked, roasted
beef, top loin petite roast, boneless, separable lean only, trimmed to 1/8" fat, choice, cooked, roasted
beef, top loin petite roast, boneless, separable lean only, trimmed to 1/8" fat, select, cooked, roasted
beef, top loin petite roast/filet, boneless, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, top loin petite roast/filet, boneless, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, top loin petite roast/filet, boneless, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, top loin petite roast/filet, boneless, separable lean only, trimmed to 1/8" fat, all grades, raw
beef, top loin petite roast/filet, boneless, separable lean only, trimmed to 1/8" fat, choice, raw
beef, top loin petite roast/filet, boneless, separable lean only, trimmed to 1/8" fat, select, raw
beef, top sirloin, steak, separable lean and fat, trimmed to 0" fat, all grades, cooked, broiled
beef, top sirloin, steak, separable lean and fat, trimmed to 0" fat, choice, cooked, broiled
beef, top sirloin, steak, separable lean and fat, trimmed to 0" fat, select, cooked, broiled
beef, top sirloin, steak, separable lean and fat, trimmed to 1/8" fat, all grades, cooked, broiled
beef, top sirloin, steak, separable lean and fat, trimmed to 1/8" fat, all grades, raw
beef, top sirloin, steak, separable lean and fat, trimmed to 1/8" fat, choice, cooked, broiled
beef, top sirloin, steak, separable lean and fat, trimmed to 1/8" fat, choice, cooked, pan-fried
beef, top sirloin, steak, separable lean and fat, trimmed to 1/8" fat, choice, raw
beef, top sirloin, steak, separable lean and fat, trimmed to 1/8" fat, select, cooked, broiled
beef, top sirloin, steak, separable lean and fat, trimmed to 1/8" fat, select, raw
beef, top sirloin, steak, separable lean only, trimmed to 0" fat, all grades, cooked, broiled
beef, top sirloin, steak, separable lean only, trimmed to 0" fat, choice, cooked, broiled
beef, top sirloin, steak, separable lean only, trimmed to 0" fat, select, cooked, broiled
beef, top sirloin, steak, separable lean only, trimmed to 1/8" fat, all grades, cooked, broiled
beef, top sirloin, steak, separable lean only, trimmed to 1/8" fat, all grades, raw
beef, top sirloin, steak, separable lean only, trimmed to 1/8" fat, choice, cooked, broiled
beef, top sirloin, steak, separable lean only, trimmed to 1/8" fat, choice, raw
beef, top sirloin, steak, separable lean only, trimmed to 1/8" fat, select, cooked, broiled
beef, top sirloin, steak, separable lean only, trimmed to 1/8" fat, select, raw
beef, variety meats and by-products, brain, cooked, pan-fried
beef, variety meats and by-products, brain, cooked, simmered
beef, variety meats and by-products, brain, raw
beef, variety meats and by-products, heart, cooked, simmered
beef, variety meats and by-products, heart, raw
beef, variety meats and by-products, kidneys, cooked, simmered
beef, variety meats and by-products, kidneys, raw
beef, variety meats and by-products, liver, cooked, braised
beef, variety meats and by-products, liver, cooked, pan-fried
beef, variety meats and by-products, liver, raw
beef, variety meats and by-products, lungs, cooked, braised
beef, variety meats and by-products, lungs, raw
beef, variety meats and by-products, mechanically separated beef, raw
beef, variety meats and by-products, pancreas, cooked, braised
beef, variety meats and by-products, pancreas, raw
beef, variety meats and by-products, spleen, cooked, braised
beef, variety meats and by-products, spleen, raw
beef, variety meats and by-products, suet, raw
beef, variety meats and by-products, thymus, cooked, braised
beef, variety meats and by-products, thymus, raw
beef, variety meats and by-products, tongue, cooked, simmered
beef, variety meats and by-products, tongue, raw
beef, variety meats and by-products, tripe, cooked, simmered
beef, variety meats and by-products, tripe, raw
beerwurst, beer salami, pork
beerwurst, beer salami, pork and beef
beerwurst, pork and beef
beet greens, cooked, boiled, drained, with salt
beet greens, cooked, boiled, drained, without salt
beet greens, raw
beets, canned, drained solids
beets, canned, no salt added, solids and liquids
beets, canned, regular pack, solids and liquids
beets, cooked, boiled, drained
beets, cooked, boiled. drained, with salt
beets, harvard, canned, solids and liquids
beets, pickled, canned, solids and liquids
beets, raw
beverage, instant breakfast powder, chocolate, not reconstituted
beverage, instant breakfast powder, chocolate, sugar-free, not reconstituted
beverage, milkshake mix, dry, not chocolate
beverages,  energy drink, citrus
beverages, abbott, eas soy protein powder
beverages, abbott, eas whey protein powder
beverages, abbott, ensure plus, ready-to-drink
beverages, abbott, ensure, nutritional shake, ready-to-drink
beverages, acai berry drink, fortified
beverages, almond milk, chocolate, ready-to-drink
beverages, almond milk, sweetened, vanilla flavor, ready-to-drink
beverages, almond milk, unsweetened, shelf stable
beverages, aloe vera juice drink, fortified with vitamin c
beverages, amber, hard cider
beverages, apple juice drink, light, fortified with vitamin c
beverages, arizona, tea, ready-to-drink, lemon
beverages, carbonated, club soda
beverages, carbonated, cola, fast-food cola
beverages, carbonated, cola, regular
beverages, carbonated, cola, without caffeine
beverages, carbonated, ginger ale
beverages, carbonated, grape soda
beverages, carbonated, lemon-lime soda, no caffeine
beverages, carbonated, limeade, high caffeine
beverages, carbonated, low calorie, cola or pepper-type, with aspartame, contains caffeine
beverages, carbonated, low calorie, cola or pepper-type, with aspartame, without caffeine
beverages, carbonated, low calorie, cola or pepper-types, with sodium saccharin, contains caffeine
beverages, carbonated, low calorie, other than cola or pepper,  without caffeine
beverages, carbonated, low calorie, other than cola or pepper, with aspartame, contains caffeine
beverages, carbonated, orange
beverages, carbonated, pepper-type, contains caffeine
beverages, carbonated, reduced sugar, cola, contains caffeine and sweeteners
beverages, carbonated, root beer
beverages, carbonated, sprite, lemon-lime, without caffeine
beverages, carbonated, tonic water
beverages, carob-flavor beverage mix, powder
beverages, carob-flavor beverage mix, powder, prepared with whole milk
beverages, chocolate almond milk, unsweetened, shelf-stable, fortified with vitamin d2 and e
beverages, chocolate drink, milk and soy based, ready to drink, fortified
beverages, chocolate malt powder, prepared with 1% milk, fortified
beverages, chocolate malt, powder, prepared with fat free milk
beverages, chocolate powder, no sugar added
beverages, chocolate syrup
beverages, chocolate syrup, prepared with whole milk
beverages, chocolate-flavor beverage mix for milk, powder, with added nutrients
beverages, chocolate-flavor beverage mix for milk, powder, with added nutrients, prepared with whole milk
beverages, chocolate-flavor beverage mix, powder, prepared with whole milk
beverages, chocolate-flavored drink, whey and milk based
beverages, citrus fruit juice drink, frozen concentrate
beverages, citrus fruit juice drink, frozen concentrate, prepared with water
beverages, clam and tomato juice, canned
beverages, coca-cola, powerade, lemon-lime flavored, ready-to-drink
beverages, cocktail mix, non-alcoholic, concentrated, frozen
beverages, cocoa mix, low calorie, powder, with added calcium, phosphorus, aspartame, without added sodium or vitamin a
beverages, cocoa mix, nestle, hot cocoa mix rich chocolate with marshmallows
beverages, cocoa mix, no sugar added, powder
beverages, cocoa mix, powder
beverages, cocoa mix, powder, prepared with water
beverages, cocoa mix, with aspartame, powder, prepared with water
beverages, coconut milk, sweetened, fortified with calcium, vitamins a, b12, d2
beverages, coconut water, ready-to-drink, unsweetened
beverages, coffee and cocoa, instant, decaffeinated, with whitener and low calorie sweetener
beverages, coffee substitute, cereal grain beverage, powder
beverages, coffee substitute, cereal grain beverage, powder, prepared with whole milk
beverages, coffee substitute, cereal grain beverage, prepared with water
beverages, coffee, brewed, breakfast blend
beverages, coffee, brewed, espresso, restaurant-prepared
beverages, coffee, brewed, espresso, restaurant-prepared, decaffeinated
beverages, coffee, brewed, prepared with tap water
beverages, coffee, brewed, prepared with tap water, decaffeinated
beverages, coffee, instant, chicory
beverages, coffee, instant, decaffeinated, powder
beverages, coffee, instant, decaffeinated, prepared with water
beverages, coffee, instant, mocha, sweetened
beverages, coffee, instant, regular, half the caffeine
beverages, coffee, instant, regular, powder
beverages, coffee, instant, regular, prepared with water
beverages, coffee, instant, vanilla, sweetened, decaffeinated, with non dairy creamer
beverages, coffee, instant, with chicory
beverages, coffee, instant, with whitener, reduced calorie
beverages, coffee, ready to drink, iced, mocha, milk based
beverages, coffee, ready to drink, milk based, sweetened
beverages, coffee, ready to drink, vanilla, light, milk based, sweetened
beverages, cranberry juice cocktail
beverages, cranberry-apple juice drink, bottled
beverages, cranberry-apple juice drink, low calorie, with vitamin c added
beverages, cranberry-apricot juice drink, bottled
beverages, cranberry-grape juice drink, bottled
beverages, cytosport, muscle milk, ready-to-drink
beverages, dairy drink mix, chocolate, reduced calorie, with aspartame, powder, prepared with water and ice
beverages, dairy drink mix, chocolate, reduced calorie, with low-calorie sweeteners, powder
beverages, drink mix, quaker oats, gatorade, orange flavor, powder
beverages, eggnog-flavor mix, powder, prepared with whole milk
beverages, energy drink with carbonated water and high fructose corn syrup
beverages, energy drink, amp
beverages, energy drink, amp, sugar free
beverages, energy drink, full throttle
beverages, energy drink, monster, fortified with vitamins c, b2, b3, b6, b12
beverages, energy drink, red bull
beverages, energy drink, red bull, sugar free, with added caffeine, niacin, pantothenic acid, vitamins b6 and b12
beverages, energy drink, rockstar
beverages, energy drink, rockstar, sugar free
beverages, energy drink, sugar free
beverages, energy drink, vault zero, sugar-free, citrus flavor
beverages, energy drink, vault, citrus flavor
beverages, fruit flavored drink containing less than 3% fruit juice, with high vitamin c
beverages, fruit flavored drink, less than 3% juice, not fortified with vitamin c
beverages, fruit flavored drink, reduced sugar, greater than 3% fruit juice, high vitamin c, added calcium
beverages, fruit juice drink, greater than 3% fruit juice, high vitamin c and added thiamin
beverages, fruit juice drink, greater than 3% juice, high vitamin c
beverages, fruit juice drink, reduced sugar, with vitamin e added
beverages, fruit punch drink, frozen concentrate
beverages, fruit punch drink, frozen concentrate, prepared with water
beverages, fruit punch drink, with added nutrients, canned
beverages, fruit punch drink, without added nutrients, canned
beverages, fruit punch juice drink, frozen concentrate
beverages, fruit punch juice drink, frozen concentrate, prepared with water
beverages, fruit punch-flavor drink, powder, without added sodium, prepared with water
beverages, fruit-flavored drink, dry powdered mix, low calorie, with aspartame
beverages, fruit-flavored drink, powder, with high vitamin c with other added vitamins, low calorie
beverages, fuze, orange mango, fortified with vitamins a, c, e, b6
beverages, gerolsteiner brunnen gmbh & co. kg (gerolsteiner), naturally sparkling, mineral bottled water
beverages, gerolsteiner brunnen gmbh & co. kg,gerolsteiner naturally sparkling mineral water,
beverages, grape drink, canned
beverages, grape juice drink, canned
beverages, horchata, as served in restaurant
beverages, horchata, dry mix, unprepared, variety of brands, all with morro seeds
beverages, icelandic, glacial natural spring water
beverages, kellogg's special k20 protein powder
beverages, kellogg's, special k protein shake
beverages, kiwi strawberry juice drink
beverages, kraft, coffee, instant, french vanilla cafe
beverages, lemonade fruit juice drink light, fortified with vitamin e and c
beverages, lemonade, frozen concentrate, pink, prepared with water
beverages, lemonade, powder
beverages, lemonade-flavor drink, powder
beverages, lemonade-flavor drink, powder, prepared with water
beverages, lipton brisk, tea, black, ready-to-drink, lemon
beverages, malt liquor beverage
beverages, malted drink mix, chocolate, powder
beverages, malted drink mix, chocolate, powder, prepared with whole milk
beverages, malted drink mix, chocolate, with added nutrients, powder, prepared with whole milk
beverages, malted drink mix, natural, powder, dairy based.
beverages, malted drink mix, natural, powder, prepared with whole milk
beverages, malted drink mix, natural, with added nutrients, powder, prepared with whole milk
beverages, meal supplement drink, canned, peanut flavor
beverages, milk beverage, reduced fat, flavored and sweetened, ready-to-drink,  added calcium, vitamin a and vitamin d
beverages, minute maid, lemonada, limeade
beverages, mixed vegetable and fruit juice drink, with added nutrients
beverages, monster energy drink, low carb
beverages, motts, apple juice light, fortified with vitamin c
beverages, nestea, tea, black, ready-to-drink, lemon
beverages, nestle, boost plus, nutritional drink, ready-to-drink
beverages, nutritional shake mix, high protein, powder
beverages, ocean spray, cran cherry
beverages, ocean spray, cran grape
beverages, ocean spray, cran lemonade
beverages, ocean spray, cran pomegranate
beverages, ocean spray, cran raspberry juice drink
beverages, ocean spray, cran-energy, cranberry energy juice drink
beverages, ocean spray, cranberry-apple juice drink, bottled
beverages, ocean spray, diet cran cherry
beverages, ocean spray, diet cranberry juice
beverages, ocean spray, light cranberry
beverages, ocean spray, light cranberry and raspberry flavored juice
beverages, ocean spray, light cranberry, concord grape
beverages, ocean spray, ruby red cranberry
beverages, ocean spray, white cranberry peach
beverages, ocean spray, white cranberry strawberry flavored juice drink
beverages, orange and apricot juice drink, canned
beverages, orange breakfast drink, ready-to-drink, with added nutrients
beverages, orange drink, breakfast type, with juice and pulp, frozen concentrate
beverages, orange drink, breakfast type, with juice and pulp, frozen concentrate, prepared with water
beverages, orange drink, canned, with added vitamin c
beverages, orange juice drink
beverages, orange juice, light, no pulp
beverages, orange-flavor drink, breakfast type, low calorie, powder
beverages, orange-flavor drink, breakfast type, powder
beverages, orange-flavor drink, breakfast type, powder, prepared with water
beverages, orange-flavor drink, breakfast type, with pulp, frozen concentrate, prepared with water
beverages, orange-flavor drink, breakfast type, with pulp, frozen concentrate. not manufactured anymore.
beverages, ovaltine, chocolate malt powder
beverages, ovaltine, classic malt powder
beverages, pepsico quaker, gatorade g2, low calorie
beverages, pepsico quaker, gatorade, g performance o 2, ready-to-drink.
beverages, pineapple and grapefruit juice drink, canned
beverages, pineapple and orange juice drink, canned
beverages, powerade zero ion4, calorie-free, assorted flavors
beverages, powerade, zero, mixed berry
beverages, propel zero, fruit-flavored, non-carbonated
beverages, protein powder soy based
beverages, protein powder whey based
beverages, rice milk, unsweetened
beverages, rich chocolate, powder
beverages, shake, fast food, strawberry
beverages, slimfast, meal replacement,  high protein shake, ready-to-drink, 3-2-1 plan
beverages, snapple, tea, black and green, ready to drink, lemon, diet
beverages, snapple, tea, black and green, ready to drink, peach, diet
beverages, strawberry-flavor beverage mix, powder, prepared with whole milk
beverages, tea, black, brewed, prepared with distilled water
beverages, tea, black, brewed, prepared with tap water
beverages, tea, black, brewed, prepared with tap water, decaffeinated
beverages, tea, black, ready to drink
beverages, tea, black, ready to drink, decaffeinated
beverages, tea, black, ready to drink, decaffeinated, diet
beverages, tea, black, ready-to-drink, lemon, diet
beverages, tea, black, ready-to-drink, lemon, sweetened
beverages, tea, black, ready-to-drink, peach, diet
beverages, tea, green, brewed, decaffeinated
beverages, tea, green, brewed, regular
beverages, tea, green, instant, decaffeinated, lemon, unsweetened, fortified with vitamin c
beverages, tea, green, ready to drink, ginseng and honey, sweetened
beverages, tea, green, ready to drink, unsweetened
beverages, tea, green, ready-to-drink, citrus, diet, fortified with vitamin c
beverages, tea, green, ready-to-drink, diet
beverages, tea, green, ready-to-drink, sweetened
beverages, tea, herb, brewed, chamomile
beverages, tea, herb, other than chamomile, brewed
beverages, tea, hibiscus, brewed
beverages, tea, instant, decaffeinated, lemon, diet
beverages, tea, instant, decaffeinated, lemon, sweetened
beverages, tea, instant, decaffeinated, unsweetened
beverages, tea, instant, lemon, diet
beverages, tea, instant, lemon, sweetened, powder
beverages, tea, instant, lemon, sweetened, prepared with water
beverages, tea, instant, lemon, unsweetened
beverages, tea, instant, lemon, with added ascorbic acid
beverages, tea, instant, sweetened with sodium saccharin, lemon-flavored, powder
beverages, tea, instant, unsweetened, powder
beverages, tea, instant, unsweetened, prepared with water
beverages, tea, oolong, brewed
beverages, tea, ready-to-drink, lemon, diet
beverages, the coca-cola company, dasani, water, bottled, non-carbonated
beverages, the coca-cola company, glaceau vitamin water, revive fruit punch, fortified
beverages, the coca-cola company, hi-c flashin' fruit punch
beverages, the coca-cola company, minute maid, lemonade
beverages, the coca-cola company, nos energy drink, original, grape, loaded cherry, charged citrus, fortified with vitamins b6 and b12
beverages, the coca-cola company, nos zero, energy drink, sugar-free with guarana, fortified with vitamins b6 and b12
beverages, tropical punch, ready-to-drink
beverages, unilever, slimfast shake mix, high protein, whey powder, 3-2-1 plan,
beverages, unilever, slimfast shake mix, powder, 3-2-1 plan
beverages, unilever, slimfast, meal replacement, regular, ready-to-drink,  3-2-1 plan
beverages, v8 splash juice drinks, berry blend
beverages, v8 splash juice drinks, diet berry blend
beverages, v8 splash juice drinks, diet fruit medley
beverages, v8 splash juice drinks, diet strawberry kiwi
beverages, v8 splash juice drinks, diet tropical blend
beverages, v8 splash juice drinks, fruit medley
beverages, v8 splash juice drinks, guava passion fruit
beverages, v8 splash juice drinks, mango peach
beverages, v8 splash juice drinks, orange pineapple
beverages, v8 splash juice drinks, orchard blend
beverages, v8 splash juice drinks, strawberry banana
beverages, v8 splash juice drinks, strawberry kiwi
beverages, v8 splash juice drinks, tropical blend
beverages, v8 splash smoothies, peach mango
beverages, v8 splash smoothies, strawberry banana
beverages, v8 splash smoothies, tropical colada
beverages, v8 v- fusion juices, acai berry
beverages, v8 v-fusion juices, peach mango
beverages, v8 v-fusion juices, strawberry banana
beverages, v8 v-fusion juices, tropical
beverages, vegetable and fruit juice blend, 100% juice, with added vitamins a, c, e
beverages, vegetable and fruit juice drink, reduced calorie, with low-calorie sweetener, added vitamin c
beverages, water with added vitamins and minerals, bottles, sweetened, assorted fruit flavors
beverages, water, bottled, non-carbonated, calistoga
beverages, water, bottled, non-carbonated, crystal geyser
beverages, water, bottled, non-carbonated, dannon
beverages, water, bottled, non-carbonated, dannon fluoride to go
beverages, water, bottled, non-carbonated, evian
beverages, water, bottled, non-carbonated, pepsi, aquafina
beverages, water, bottled, perrier
beverages, water, bottled, poland spring
beverages, water, bottled, yumberry, pomegranate with anti-oxidants, zero calories
beverages, water, tap, drinking
beverages, water, tap, municipal
beverages, water, tap, well
beverages, wendy's, tea, ready-to-drink, unsweetened
beverages, whey protein powder isolate
beverages, whiskey sour mix, bottled
beverages, whiskey sour mix, powder
beverages, wine, non-alcoholic
beverages, yellow green colored citrus soft drink with caffeine
beverages, zevia, cola
beverages, zevia, cola, caffeine free
biscuits, mixed grain, refrigerated dough
biscuits, plain or buttermilk, dry mix
biscuits, plain or buttermilk, dry mix, prepared
biscuits, plain or buttermilk, frozen, baked
biscuits, plain or buttermilk, prepared from recipe
biscuits, plain or buttermilk, refrigerated dough, higher fat
biscuits, plain or buttermilk, refrigerated dough, higher fat, baked
biscuits, plain or buttermilk, refrigerated dough, lower fat
biscuits, plain or buttermilk, refrigerated dough, lower fat, baked
bison, ground, grass-fed, cooked
bison, ground, grass-fed, raw
blackberries, canned, heavy syrup, solids and liquids
blackberries, frozen, unsweetened
blackberries, raw
blackberries, wild, raw (alaska native)
blackberry juice, canned
blood sausage
blueberries, canned, heavy syrup, solids and liquids
blueberries, canned, light syrup, drained
blueberries, dried, sweetened
blueberries, frozen, sweetened
blueberries, frozen, unsweetened
blueberries, raw
blueberries, wild, canned, heavy syrup, drained
blueberries, wild, frozen
blueberries, wild, frozen (alaska native)
blueberries, wild, raw (alaska native)
bockwurst, pork, veal, raw
bologna, beef
bologna, beef and pork
bologna, beef and pork, low fat
bologna, beef, low fat
bologna, chicken, pork
bologna, chicken, pork, beef
bologna, chicken, turkey, pork
bologna, meat and poultry
bologna, pork
bologna, pork and turkey, lite
bologna, pork, turkey and beef
bologna, turkey
borage, cooked, boiled, drained, with salt
borage, cooked, boiled, drained, without salt
borage, raw
boysenberries, canned, heavy syrup
boysenberries, frozen, unsweetened
bratwurst, beef and pork, smoked
bratwurst, chicken, cooked
bratwurst, pork, beef and turkey, lite, smoked
bratwurst, pork, cooked
bratwurst, veal, cooked
braunschweiger (a liver sausage), pork
bread crumbs, dry, grated, plain
bread crumbs, dry, grated, seasoned
bread sticks, plain
bread stuffing, bread, dry mix
bread stuffing, bread, dry mix, prepared
bread stuffing, cornbread, dry mix
bread stuffing, cornbread, dry mix, prepared
bread, banana, prepared from recipe, made with margarine
bread, blue corn, somiviki (hopi)
bread, boston brown, canned
bread, chapati or roti, plain, commercially prepared
bread, chapati or roti, whole wheat, commercially prepared, frozen
bread, cheese
bread, cinnamon
bread, cornbread, dry mix, enriched (includes corn muffin mix)
bread, cornbread, dry mix, prepared with 2% milk, 80% margarine, and eggs
bread, cornbread, dry mix, unenriched (includes corn muffin mix)
bread, cornbread, prepared from recipe, made with low fat (2%) milk
bread, cracked-wheat
bread, egg
bread, egg, toasted
bread, french or vienna (includes sourdough)
bread, french or vienna, toasted (includes sourdough)
bread, french or vienna, whole wheat
bread, gluten-free, white, made with potato extract, rice starch, and rice flour
bread, gluten-free, white, made with rice flour, corn starch, and/or tapioca
bread, gluten-free, white, made with tapioca starch and brown rice flour
bread, gluten-free, whole grain, made with tapioca starch and brown rice flour
bread, irish soda, prepared from recipe
bread, italian
bread, kneel down (navajo)
bread, multi-grain (includes whole-grain)
bread, multi-grain, toasted (includes whole-grain)
bread, naan, plain, commercially prepared, refrigerated
bread, naan, whole wheat, commercially prepared, refrigerated
bread, oat bran
bread, oat bran, toasted
bread, oatmeal
bread, oatmeal, toasted
bread, pan dulce, sweet yeast bread
bread, paratha, whole wheat, commercially prepared, frozen
bread, pita, white, enriched
bread, pita, white, unenriched
bread, pita, whole-wheat
bread, potato
bread, pound cake type, pan de torta salvadoran
bread, protein (includes gluten)
bread, protein, (includes gluten), toasted
bread, pumpernickel
bread, pumpernickel, toasted
bread, raisin, enriched
bread, raisin, enriched, toasted
bread, raisin, unenriched
bread, reduced-calorie, oat bran
bread, reduced-calorie, oat bran, toasted
bread, reduced-calorie, oatmeal
bread, reduced-calorie, rye
bread, reduced-calorie, wheat
bread, reduced-calorie, white
bread, rice bran
bread, rice bran, toasted
bread, roll, mexican, bollilo
bread, rye
bread, rye, toasted
bread, salvadoran sweet cheese (quesadilla salvadorena)
bread, wheat
bread, wheat bran
bread, wheat germ, toasted
bread, wheat, sprouted
bread, wheat, sprouted, toasted
bread, wheat, toasted
bread, white wheat
bread, white, commercially prepared (includes soft bread crumbs)
bread, white, commercially prepared, low sodium, no salt
bread, white, commercially prepared, toasted
bread, white, commercially prepared, toasted, low sodium no salt
bread, white, prepared from recipe, made with low fat (2%) milk
bread, white, prepared from recipe, made with nonfat dry milk
bread, whole-wheat, commercially prepared
bread, whole-wheat, commercially prepared, toasted
bread, whole-wheat, prepared from recipe
bread, whole-wheat, prepared from recipe, toasted
breadfruit, raw
breakfast bar, corn flake crust with fruit
breakfast bars, oats, sugar, raisins, coconut (include granola bar)
breakfast tart, low fat
broadbeans (fava beans), mature seeds, canned
broadbeans (fava beans), mature seeds, cooked, boiled, with salt
broadbeans (fava beans), mature seeds, cooked, boiled, without salt
broadbeans (fava beans), mature seeds, raw
broadbeans, immature seeds, cooked, boiled, drained, with salt
broadbeans, immature seeds, cooked, boiled, drained, without salt
broadbeans, immature seeds, raw
broccoli raab, cooked
broccoli raab, raw
broccoli, chinese, cooked
broccoli, chinese, raw
broccoli, cooked, boiled, drained, with salt
broccoli, cooked, boiled, drained, without salt
broccoli, flower clusters, raw
broccoli, frozen, chopped, cooked, boiled, drained, with salt
broccoli, frozen, chopped, cooked, boiled, drained, without salt
broccoli, frozen, chopped, unprepared
broccoli, frozen, spears, cooked, boiled, drained, with salt
broccoli, frozen, spears, cooked, boiled, drained, without salt
broccoli, frozen, spears, unprepared
broccoli, leaves, raw
broccoli, raw
broccoli, stalks, raw
brotwurst, pork, beef, link
brussels sprouts, cooked, boiled, drained, with salt
brussels sprouts, cooked, boiled, drained, without salt
brussels sprouts, frozen, cooked, boiled, drained, with salt
brussels sprouts, frozen, cooked, boiled, drained, without salt
brussels sprouts, frozen, unprepared
brussels sprouts, raw
buckwheat
buckwheat flour, whole-groat
buckwheat groats, roasted, cooked
buckwheat groats, roasted, dry
buffalo, free range, top round steak, cooked (shoshone bannock)
buffalo, free range, top round steak, raw (shoshone bannock)
bulgur, cooked
bulgur, dry
burdock root, cooked, boiled, drained, with salt
burdock root, cooked, boiled, drained, without salt
burdock root, raw
burger king, cheeseburger
burger king, chicken strips
burger king, croissan'wich with egg and cheese
burger king, croissan'wich with sausage and cheese
burger king, croissan'wich with sausage, egg and cheese
burger king, double cheeseburger
burger king, double whopper, no cheese
burger king, double whopper, with cheese
burger king, french fries
burger king, french toast sticks
burger king, hamburger
burger king, hash brown rounds
burger king, onion rings
burger king, original chicken sandwich
burger king, premium fish sandwich
burger king, vanilla shake
burger king, whopper, no cheese
burger king, whopper, with cheese
burrito, bean and cheese, frozen
burrito, beef and bean, frozen
burrito, beef and bean, microwaved
butter oil, anhydrous
butter replacement, without fat, powder
butter, light, stick, with salt
butter, light, stick, without salt
butter, salted
butter, whipped, with salt
butter, without salt
butterbur, (fuki), raw
butterbur, canned
butterbur, cooked, boiled, drained, with salt
butterbur, cooked, boiled, drained, without salt
cabbage, chinese (pak-choi), cooked, boiled, drained, with salt
cabbage, chinese (pak-choi), cooked, boiled, drained, without salt
cabbage, chinese (pak-choi), raw
cabbage, chinese (pe-tsai), cooked, boiled, drained, with salt
cabbage, chinese (pe-tsai), cooked, boiled, drained, without salt
cabbage, chinese (pe-tsai), raw
cabbage, common (danish, domestic, and pointed types), freshly harvest, raw
cabbage, common (danish, domestic, and pointed types), stored, raw
cabbage, common, cooked, boiled, drained, with salt
cabbage, cooked, boiled, drained, without salt
cabbage, japanese style, fresh, pickled
cabbage, kimchi
cabbage, mustard, salted
cabbage, napa, cooked
cabbage, raw
cabbage, red, cooked, boiled, drained, with salt
cabbage, red, cooked, boiled, drained, without salt
cabbage, red, raw
cabbage, savoy, cooked, boiled, drained, with salt
cabbage, savoy, cooked, boiled, drained, without salt
cabbage, savoy, raw
cake, angelfood, commercially prepared
cake, angelfood, dry mix
cake, angelfood, dry mix, prepared
cake, boston cream pie, commercially prepared
cake, cherry fudge with chocolate frosting
cake, chocolate, commercially prepared with chocolate frosting, in-store bakery
cake, chocolate, prepared from recipe without frosting
cake, fruitcake, commercially prepared
cake, gingerbread, dry mix
cake, gingerbread, prepared from recipe
cake, pineapple upside-down, prepared from recipe
cake, pound, bimbo bakeries usa, panque casero, home baked style
cake, pound, commercially prepared, butter (includes fresh and frozen)
cake, pound, commercially prepared, fat-free
cake, pound, commercially prepared, other than all butter, enriched
cake, pound, commercially prepared, other than all butter, unenriched
cake, pudding-type, carrot, dry mix
cake, pudding-type, chocolate, dry mix
cake, pudding-type, german chocolate, dry mix
cake, pudding-type, marble, dry mix
cake, pudding-type, white, enriched, dry mix
cake, pudding-type, white, unenriched, dry mix
cake, pudding-type, yellow, dry mix
cake, shortcake, biscuit-type, prepared from recipe
cake, snack cakes, creme-filled, chocolate with frosting
cake, snack cakes, creme-filled, chocolate with frosting, low-fat, with added fiber
cake, snack cakes, creme-filled, sponge
cake, snack cakes, not chocolate, with icing or filling, low-fat, with added fiber
cake, sponge, commercially prepared
cake, sponge, prepared from recipe
cake, white, dry mix, special dietary (includes lemon-flavored)
cake, white, prepared from recipe with coconut frosting
cake, white, prepared from recipe without frosting
cake, yellow, commercially prepared, with chocolate frosting, in-store bakery
cake, yellow, commercially prepared, with vanilla frosting
cake, yellow, enriched, dry mix
cake, yellow, light, dry mix
cake, yellow, prepared from recipe without frosting
cake, yellow, unenriched, dry mix
campbell's brown sugar and bacon flavored baked beans
campbell's chunky microwavable bowls, beef with country vegetables soup, ready-to-serve
campbell's chunky microwavable bowls, chicken and dumplings soup, ready-to-serve
campbell's chunky microwavable bowls, classic chicken noodle, ready-to-serve
campbell's chunky microwavable bowls, grilled chicken and sausage gumbo, ready-to-serve
campbell's chunky microwavable bowls, new england clam chowder, ready-to-serve
campbell's chunky microwavable bowls, old fashioned vegetable beef soup, ready-to-serve
campbell's chunky microwavable bowls, sirloin burger with country vegetables soup, ready-to-serve
campbell's chunky soups, baked potato with cheddar & bacon bits soup
campbell's chunky soups, baked potato with steak & cheese soup
campbell's chunky soups, beef rib roast with potatoes & herbs soup
campbell's chunky soups, beef with country vegetables soup
campbell's chunky soups, beef with white and wild rice soup
campbell's chunky soups, chicken broccoli cheese & potato soup
campbell's chunky soups, chicken corn chowder
campbell's chunky soups, fajita chicken with rice & beans soup
campbell's chunky soups, firehouse - hot & spicy beef & bean chili
campbell's chunky soups, grilled chicken & sausage gumbo soup
campbell's chunky soups, grilled chicken with vegetables & pasta soup
campbell's chunky soups, grilled sirloin steak with hearty vegetables soup
campbell's chunky soups, grilled steak- steak chili with beans
campbell's chunky soups, healthy request microwavable bowls, chicken noodle soup
campbell's chunky soups, healthy request microwavable bowls, grilled chicken & sausage gumbo soup
campbell's chunky soups, healthy request new england clam chowder
campbell's chunky soups, healthy request vegetable soup
campbell's chunky soups, hearty bean 'n' ham soup
campbell's chunky soups, hearty beef barley soup
campbell's chunky soups, hearty chicken with vegetables soup
campbell's chunky soups, manhattan clam chowder
campbell's chunky soups, old fashioned potato ham chowder
campbell's chunky soups, old fashioned vegetable beef soup
campbell's chunky soups, roadhouse - beef & bean chili
campbell's chunky soups, salisbury steak with mushrooms & onions soup
campbell's chunky soups, savory chicken with white & wild rice soup
campbell's chunky soups, savory pot roast soup
campbell's chunky soups, savory vegetable soup
campbell's chunky soups, slow roasted beef with mushrooms soup
campbell's chunky soups, split pea 'n' ham soup
campbell's chunky soups, steak 'n' potato soup
campbell's chunky, classic chicken noodle soup
campbell's chunky, creamy chicken and dumplings soup
campbell's chunky, healthy request chicken noodle soup
campbell's chunky, new england clam chowder
campbell's healthy request, chicken noodle soup, condensed
campbell's healthy request, cream of mushroom soup, condensed
campbell's healthy request, homestyle chicken noodle soup, condensed
campbell's homestyle butternut squash bisque
campbell's homestyle chicken with white & wild rice soup
campbell's homestyle harvest tomato with basil soup
campbell's homestyle healthy request chicken with whole grain pasta soup
campbell's homestyle healthy request mexican style chicken tortilla
campbell's homestyle italian-style wedding soup
campbell's homestyle light italian-style wedding soup
campbell's homestyle light new england clam chowder
campbell's homestyle mexican style chicken tortilla soup
campbell's homestyle microwaveable bowls, healthy request italian wedding soup
campbell's homestyle microwaveable bowls, healthy request mexican style tortilla
campbell's homestyle minestrone soup
campbell's homestyle new england clam chowder
campbell's homestyle potato broccoli cheese soup
campbell's homestyle vegetable medley soup
campbell's low sodium soups, chicken broth
campbell's low sodium soups, chicken with noodles soup
campbell's low sodium soups, cream of mushroom soup
campbell's pork and beans
campbell's red and white - microwaveable bowls, chicken noodle soup
campbell's red and white - microwaveable bowls, chicken rice soup
campbell's red and white - microwaveable bowls, creamy tomato soup
campbell's red and white - microwaveable bowls, tomato soup
campbell's red and white - microwaveable bowls, vegetable beef soup
campbell's red and white, 25% less sodium tomato soup, condensed
campbell's red and white, bean with bacon soup, condensed
campbell's red and white, beef broth, condensed
campbell's red and white, beef consomme, condensed
campbell's red and white, beef noodle soup, condensed
campbell's red and white, beef with vegetables and barley soup, condensed
campbell's red and white, beefy mushroom soup, condensed
campbell's red and white, broccoli cheese soup, condensed
campbell's red and white, chicken alphabet soup, condensed
campbell's red and white, chicken and dumplings soup, condensed
campbell's red and white, chicken and stars soup, condensed
campbell's red and white, chicken barley with mushrooms soup, condensed
campbell's red and white, chicken broth, condensed
campbell's red and white, chicken gumbo soup, condensed
campbell's red and white, chicken noodleo's soup, condensed
campbell's red and white, chicken vegetable soup, condensed
campbell's red and white, chicken won ton soup, condensed
campbell's red and white, cream of asparagus soup, condensed
campbell's red and white, cream of broccoli soup, condensed
campbell's red and white, cream of celery soup, condensed
campbell's red and white, cream of onion soup, condensed
campbell's red and white, cream of shrimp soup, condensed
campbell's red and white, creamy chicken noodle soup, condensed
campbell's red and white, double noodle in chicken broth soup, condensed
campbell's red and white, fiesta nacho cheese soup, condensed
campbell's red and white, french onion soup, condensed
campbell's red and white, golden mushroom soup, condensed
campbell's red and white, goldfish pasta with chicken in chicken broth, condensed
campbell's red and white, green pea soup, condensed
campbell's red and white, italian style wedding soup, condensed
campbell's red and white, lentil soup, condensed
campbell's red and white, manhattan clam chowder, condensed
campbell's red and white, mega noodle in chicken broth, condensed
campbell's red and white, minestrone soup, condensed
campbell's red and white, new england clam chowder, condensed
campbell's red and white, old fashioned tomato rice soup, condensed
campbell's red and white, phineas and ferb soup, condensed
campbell's red and white, scooby-doo soup, condensed
campbell's red and white, split pea with ham and bacon soup, condensed
campbell's red and white, tomato bisque, condensed
campbell's red and white, vegetable soup, condensed
campbell's red and white, vegetarian vegetable soup, condensed
campbell's soup on the go, cheesy potato with bacon flavor soup
campbell's soup on the go, chicken & stars soup
campbell's soup on the go, chicken with mini noodles soup
campbell's soup on the go, classic tomato soup
campbell's soup on the go, creamy broccoli soup
campbell's soup on the go, creamy chicken soup
campbell's soup on the go, creamy tomato soup
campbell's soup on the go, healthy request chicken with mini noodles soup
campbell's soup on the go, healthy request classic tomato soup
campbell's soup on the go, new england clam chowder
campbell's soup on the go, vegetable beef soup
campbell's soup on the go, vegetable with mini round noodles soup
campbell's, 25% less sodium chicken noodle soup, condensed
campbell's, 25% less sodium cream of mushroom soup, condensed
campbell's, 98% fat free broccoli cheese soup, condensed
campbell's, 98% fat free cream of broccoli soup, condensed
campbell's, 98% fat free cream of celery soup, condensed
campbell's, 98% fat free cream of chicken soup, condensed
campbell's, 98% fat free cream of mushroom soup, condensed
campbell's, cheddar cheese soup, condensed
campbell's, chicken with rice soup, condensed
campbell's, cream of chicken soup, condensed
campbell's, cream of chicken with herbs soup, condensed
campbell's, cream of mushroom soup, condensed
campbell's, cream of mushroom with roasted garlic soup, condensed
campbell's, cream of potato soup, condensed
campbell's, healthy request, chicken with rice, condensed
campbell's, healthy request, cream of chicken soup, condensed
campbell's, homestyle chicken noodle soup, condensed
campbell's, organic tomato juice
campbell's, red and white, chicken noodle soup, condensed
campbell's, tomato juice
campbell's, tomato juice, low sodium
campbell's, tomato soup, condensed
campbell's, v8 100% vegetable juice
campbell's, v8 60% vegetable juice, v8 v-lite
campbell's, v8 vegetable juice, calcium enriched v8
campbell's, v8 vegetable juice, essential antioxidants v8
campbell's, v8 vegetable juice, high fiber v8
campbell's, v8 vegetable juice, low sodium spicy hot
campbell's, v8 vegetable juice, low sodium v8
campbell's, v8 vegetable juice, organic v8
campbell's, v8 vegetable juice, spicy hot v8
campbell's, vegetable beef soup, condensed
canada goose, breast meat, skinless, raw
canadian bacon, cooked, pan-fried
canadian bacon, unprepared
candied fruit
candies, 5th avenue candy bar
candies, almond joy candy bar
candies, butterscotch
candies, caramello candy bar
candies, caramels
candies, caramels, chocolate-flavor roll
candies, carob, unsweetened
candies, chocolate covered, caramel with nuts
candies, chocolate covered, low sugar or low calorie
candies, chocolate, dark, nfs (45-59% cacao solids 90%; 60-69% cacao solids 5%; 70-85% cacao solids 5%)
candies, coconut bar, not chocolate covered
candies, confectioner's coating, butterscotch
candies, confectioner's coating, peanut butter
candies, confectioner's coating, yogurt
candies, crispy bar with peanut butter filling
candies, dark chocolate coated coffee beans
candies, divinity, prepared-from-recipe
candies, fondant, prepared-from-recipe
candies, fruit snacks, with high vitamin c
candies, fudge, chocolate marshmallow, prepared-from-recipe
candies, fudge, chocolate marshmallow, with nuts, prepared-by-recipe
candies, fudge, chocolate, prepared-from-recipe
candies, fudge, chocolate, with nuts, prepared-from-recipe
candies, fudge, peanut butter, prepared-from-recipe
candies, fudge, vanilla with nuts
candies, fudge, vanilla, prepared-from-recipe
candies, gum drops, no sugar or low calorie (sorbitol)
candies, gumdrops, starch jelly pieces
candies, halavah, plain
candies, hard
candies, hard, dietetic or low calorie (sorbitol)
candies, heath bites
candies, hershey's golden almond solitaires
candies, hershey's milk chocolate with almond bites
candies, hershey's pot of gold almond bar
candies, hershey's skor toffee bar
candies, hershey's, almond joy bites
candies, hershey, kit kat big kat bar
candies, hershey, reesesticks crispy wafers, peanut butter, milk chocolate
candies, hersheys, payday bar
candies, honey-combed, with peanut butter
candies, jellybeans
candies, kit kat wafer bar
candies, krackel chocolate bar
candies, m&m mars 3 musketeers truffle crisp
candies, m&m mars pretzel chocolate candies
candies, mars snackfood us, 3 musketeers bar
candies, mars snackfood us, cocoavia blueberry and almond chocolate bar
candies, mars snackfood us, cocoavia chocolate bar
candies, mars snackfood us, cocoavia chocolate covered almonds
candies, mars snackfood us, cocoavia crispy chocolate bar
candies, mars snackfood us, dove dark chocolate
candies, mars snackfood us, dove milk chocolate
candies, mars snackfood us, m&m's almond chocolate candies
candies, mars snackfood us, m&m's crispy chocolate candies
candies, mars snackfood us, m&m's milk chocolate candies
candies, mars snackfood us, m&m's minis milk chocolate candies
candies, mars snackfood us, m&m's peanut butter chocolate candies
candies, mars snackfood us, m&m's peanut chocolate candies
candies, mars snackfood us, mars almond bar
candies, mars snackfood us, milky way bar
candies, mars snackfood us, milky way caramels, milk chocolate covered
candies, mars snackfood us, milky way caramels. dark chocolate covered
candies, mars snackfood us, milky way midnight bar
candies, mars snackfood us, pop'ables 3 musketeers brand bite size candies
candies, mars snackfood us, pop'ables milky way brand bite size candies
candies, mars snackfood us, pop'ables snickers brand bite size candies
candies, mars snackfood us, skittles original bite size candies
candies, mars snackfood us, skittles sours original
candies, mars snackfood us, skittles tropical bite size candies
candies, mars snackfood us, skittles wild berry bite size candies
candies, mars snackfood us, snickers almond bar
candies, mars snackfood us, snickers bar
candies, mars snackfood us, snickers cruncher
candies, mars snackfood us, snickers munch bar
candies, mars snackfood us, starburst fruit chews, fruit and creme
candies, mars snackfood us, starburst fruit chews, original fruits
candies, mars snackfood us, starburst fruit chews, tropical fruits
candies, mars snackfood us, starburst sour fruit chews
candies, mars snackfood us, twix caramel cookie bars
candies, mars snackfood us, twix chocolate fudge cookie bars
candies, mars snackfood us, twix peanut butter cookie bars
candies, marshmallows
candies, milk chocolate
candies, milk chocolate coated coffee beans
candies, milk chocolate coated peanuts
candies, milk chocolate coated raisins
candies, milk chocolate, with almonds
candies, milk chocolate, with rice cereal
candies, mounds candy bar
candies, mr. goodbar chocolate bar
candies, nestle, 100 grand bar
candies, nestle, after eight mints
candies, nestle, baby ruth bar
candies, nestle, bit-o'-honey candy chews
candies, nestle, butterfinger bar
candies, nestle, butterfinger crisp
candies, nestle, chunky bar
candies, nestle, crunch bar and dessert topping
candies, nestle, goobers chocolate covered peanuts
candies, nestle, oh henry! bar
candies, nestle, raisinets chocolate covered raisins
candies, nougat, with almonds
candies, peanut bar
candies, peanut brittle, prepared-from-recipe
candies, praline, prepared-from-recipe
candies, reese's bites
candies, reese's fast break, milk chocolate, peanut butter, soft nougats, candy bar
candies, reese's nutrageous candy bar
candies, reese's peanut butter cups
candies, reese's pieces candy
candies, reese's, fast break, milk chocolate peanut butter and soft nougats
candies, rolo caramels in milk chocolate
candies, semisweet chocolate
candies, semisweet chocolate, made with butter
candies, sesame crunch
candies, soft fruit and nut squares
candies, special dark chocolate bar
candies, sugar-coated almonds
candies, sweet chocolate
candies, sweet chocolate coated fondant
candies, symphony milk chocolate bar
candies, taffy, prepared-from-recipe
candies, tamarind
candies, toblerone, milk chocolate with honey and almond nougat
candies, toffee, prepared-from-recipe
candies, tootsie roll, chocolate-flavor roll
candies, truffles, prepared-from-recipe
candies, twizzlers cherry bites
candies, twizzlers nibs cherry bits
candies, twizzlers strawberry twists candy
candies, whatchamacallit candy bar
candies, white chocolate
candies, york bites
candies, york peppermint pattie
capers, canned
carambola, (starfruit), raw
carbonated beverage, chocolate-flavored soda
carbonated beverage, cream soda
carbonated beverage, low calorie, other than cola or pepper, with sodium saccharin, without caffeine
cardoon, cooked, boiled, drained, with salt
cardoon, cooked, boiled, drained, without salt
cardoon, raw
caribou, bone marrow, raw (alaska native)
caribou, eye, raw (alaska native)
caribou, hind quarter meat, raw (alaska native)
caribou, hind quarter, meat, cooked (alaska native)
caribou, liver, raw (alaska native)
caribou, rump meat, half dried (alaska native)
caribou, shoulder meat, dried (alaska native)
caribou, tongue, raw (alaska native)
carissa, (natal-plum), raw
carob flour
carrabba's italian grill, cheese ravioli with marinara sauce
carrabba's italian grill, chicken parmesan without cavatappi pasta
carrabba's italian grill, lasagne
carrabba's italian grill, spaghetti with meat sauce
carrabba's italian grill, spaghetti with pomodoro sauce
carrot juice, canned
carrot, dehydrated
carrots, baby, raw
carrots, canned, no salt added, drained solids
carrots, canned, no salt added, solids and liquids
carrots, canned, regular pack, drained solids
carrots, canned, regular pack, solids and liquids
carrots, cooked, boiled, drained, with salt
carrots, cooked, boiled, drained, without salt
carrots, frozen, cooked, boiled, drained, with salt
carrots, frozen, cooked, boiled, drained, without salt
carrots, frozen, unprepared
carrots, raw
cassava, raw
catsup
catsup, low sodium
cattail, narrow leaf shoots (northern plains indians)
cauliflower, cooked, boiled, drained, with salt
cauliflower, cooked, boiled, drained, without salt
cauliflower, frozen, cooked, boiled, drained, with salt
cauliflower, frozen, cooked, boiled, drained, without salt
cauliflower, frozen, unprepared
cauliflower, green, cooked, no salt added
cauliflower, green, cooked, with salt
cauliflower, green, raw
cauliflower, raw
celeriac, cooked, boiled, drained, with salt
celeriac, cooked, boiled, drained, without salt
celeriac, raw
celery flakes, dried
celery, cooked, boiled, drained, with salt
celery, cooked, boiled, drained, without salt
celery, raw
celtuce, raw
cereals ready-to-eat, alpen
cereals ready-to-eat, barbara's puffins, original
cereals ready-to-eat, cascadian farm, cinnamon crunch
cereals ready-to-eat, cascadian farm, honey nut o's
cereals ready-to-eat, cascadian farm, multi-grain squares
cereals ready-to-eat, chocolate-flavored frosted puffed corn
cereals ready-to-eat, familia
cereals ready-to-eat, frosted oat cereal with marshmallows
cereals ready-to-eat, general mills, 25% less sugar cinnamon toast crunch
cereals ready-to-eat, general mills, 25% less sugar trix
cereals ready-to-eat, general mills, apple cinnamon cheerios
cereals ready-to-eat, general mills, apple cinnamon chex
cereals ready-to-eat, general mills, basic 4
cereals ready-to-eat, general mills, berry berry kix
cereals ready-to-eat, general mills, berry burst cheerios, triple berry
cereals ready-to-eat, general mills, boo berry
cereals ready-to-eat, general mills, cheerios
cereals ready-to-eat, general mills, cheerios, banana nut
cereals ready-to-eat, general mills, cheerios, chocolate
cereals ready-to-eat, general mills, cheerios, yogurt burst, strawberry
cereals ready-to-eat, general mills, chocolate chex
cereals ready-to-eat, general mills, chocolate lucky charms
cereals ready-to-eat, general mills, cinnamon burst cheerios
cereals ready-to-eat, general mills, cinnamon chex
cereals ready-to-eat, general mills, cinnamon toast crunch
cereals ready-to-eat, general mills, cocoa puffs
cereals ready-to-eat, general mills, cocoa puffs, 25% reduced sugar
cereals ready-to-eat, general mills, cookie crisp
cereals ready-to-eat, general mills, corn chex
cereals ready-to-eat, general mills, count chocula
cereals ready-to-eat, general mills, dora the explorer
cereals ready-to-eat, general mills, dulce de leche cheerios
cereals ready-to-eat, general mills, fiber one 80 calories, chocolate squares
cereals ready-to-eat, general mills, fiber one 80 calories, honey squares
cereals ready-to-eat, general mills, fiber one bran cereal
cereals ready-to-eat, general mills, fiber one, caramel delight
cereals ready-to-eat, general mills, fiber one, honey clusters
cereals ready-to-eat, general mills, fiber one, nutty clusters & almonds
cereals ready-to-eat, general mills, fiber one, raisin bran clusters
cereals ready-to-eat, general mills, frankenberry
cereals ready-to-eat, general mills, frosted cheerios
cereals ready-to-eat, general mills, frosted toast crunch
cereals ready-to-eat, general mills, fruity cheerios
cereals ready-to-eat, general mills, golden grahams
cereals ready-to-eat, general mills, honey kix
cereals ready-to-eat, general mills, honey nut cheerios
cereals ready-to-eat, general mills, honey nut cheerios, medley crunch
cereals ready-to-eat, general mills, honey nut chex
cereals ready-to-eat, general mills, honey nut clusters
cereals ready-to-eat, general mills, kix
cereals ready-to-eat, general mills, lucky charms
cereals ready-to-eat, general mills, multi grain cheerios, peanut butter
cereals ready-to-eat, general mills, multi-grain cheerios
cereals ready-to-eat, general mills, nature valley low fat fruit granola
cereals ready-to-eat, general mills, oat cluster cheerios crunch
cereals ready-to-eat, general mills, oatmeal crisp, crunchy almond
cereals ready-to-eat, general mills, oatmeal crisp, hearty raisin
cereals ready-to-eat, general mills, peanut butter toast crunch
cereals ready-to-eat, general mills, raisin nut bran
cereals ready-to-eat, general mills, reese's puffs
cereals ready-to-eat, general mills, rice chex
cereals ready-to-eat, general mills, rice crunchins
cereals ready-to-eat, general mills, total raisin bran
cereals ready-to-eat, general mills, trix
cereals ready-to-eat, general mills, wheat chex
cereals ready-to-eat, general mills, wheaties
cereals ready-to-eat, general mills, whole grain total
cereals ready-to-eat, granola, homemade
cereals ready-to-eat, health valley, fiber 7 flakes
cereals ready-to-eat, kashi 7 whole grain flakes
cereals ready-to-eat, kashi 7 whole grain honey puffs
cereals ready-to-eat, kashi 7 whole grain nuggets
cereals ready-to-eat, kashi 7 whole grain puffs
cereals ready-to-eat, kashi berry blossom
cereals ready-to-eat, kashi go lean crunch!, honey almond flax
cereals ready-to-eat, kashi golean
cereals ready-to-eat, kashi golean crisp cinnamon crumble
cereals ready-to-eat, kashi golean crisp toasted berry crumble
cereals ready-to-eat, kashi golean crunch!
cereals ready-to-eat, kashi golean vanilla graham clusters
cereals ready-to-eat, kashi good friends
cereals ready-to-eat, kashi heart to heart, honey toasted oat
cereals ready-to-eat, kashi heart to heart, warm cinnamon
cereals ready-to-eat, kashi honey sunshine
cereals ready-to-eat, kashi indigo morning
cereals ready-to-eat, kashi organic promise, berry fruitful
cereals ready-to-eat, kashi organic promise, cinnamon harvest
cereals ready-to-eat, kashi organic promise, island vanilla
cereals ready-to-eat, kashi organic promise, raisin vineyard
cereals ready-to-eat, kashi organic promise, strawberry fields
cereals ready-to-eat, kashi simply maize
cereals ready-to-eat, kashi, heart to heart, oat flakes & blueberry clusters
cereals ready-to-eat, kashi, organic promise autumn wheat
cereals ready-to-eat, kellogg raisin bran with omega-3 from flaxseed
cereals ready-to-eat, kellogg scooby-doo! cereal
cereals ready-to-eat, kellogg's apple jacks with marshmallows
cereals ready-to-eat, kellogg's cinnamon jacks
cereals ready-to-eat, kellogg's crunchy nut golden honey nut flakes
cereals ready-to-eat, kellogg's frosted flakes, choco zucaritas
cereals ready-to-eat, kellogg's frosted mini-wheats bite size blueberry muffin
cereals ready-to-eat, kellogg's frosted mini-wheats little bites, chocolate
cereals ready-to-eat, kellogg's frosted mini-wheats touch of fruit in the middle, raisin
cereals ready-to-eat, kellogg's frosted mini-wheats touch of fruit in the middle, raspberry
cereals ready-to-eat, kellogg's frosted mini-wheats, big bite
cereals ready-to-eat, kellogg's krave chocolate cereal
cereals ready-to-eat, kellogg's krave double chocolate cereal
cereals ready-to-eat, kellogg's krave smores
cereals ready-to-eat, kellogg's rice krispies, gluten free
cereals ready-to-eat, kellogg's special k chocolate almond
cereals ready-to-eat, kellogg's special k chocolatey delight
cereals ready-to-eat, kellogg's special k multigrain oats and honey
cereals ready-to-eat, kellogg's, frosted mini-wheats bite size strawberry delight
cereals ready-to-eat, kellogg's, frosted mini-wheats, maple & brown sugar, bite size
cereals ready-to-eat, kellogg's, reduced sugar frosted flakes cereal
cereals ready-to-eat, kellogg's, special k gluten free, touch of brown sugar
cereals ready-to-eat, kellogg's, special k protein plus
cereals ready-to-eat, kellogg's, special k protein, cinnamon brown sugar crunch
cereals ready-to-eat, kellogg's, special k vanilla almond
cereals ready-to-eat, kellogg, kellogg's all-bran bran buds
cereals ready-to-eat, kellogg, kellogg's all-bran complete wheat flakes
cereals ready-to-eat, kellogg, kellogg's all-bran original
cereals ready-to-eat, kellogg, kellogg's apple jacks
cereals ready-to-eat, kellogg, kellogg's cinnabon cereal
cereals ready-to-eat, kellogg, kellogg's cocoa krispies
cereals ready-to-eat, kellogg, kellogg's corn flakes
cereals ready-to-eat, kellogg, kellogg's corn pops
cereals ready-to-eat, kellogg, kellogg's cracklin' oat bran
cereals ready-to-eat, kellogg, kellogg's crispix
cereals ready-to-eat, kellogg, kellogg's froot loops
cereals ready-to-eat, kellogg, kellogg's frosted flakes
cereals ready-to-eat, kellogg, kellogg's frosted mini-wheats, bite size
cereals ready-to-eat, kellogg, kellogg's frosted mini-wheats, little bites
cereals ready-to-eat, kellogg, kellogg's frosted rice krispies
cereals ready-to-eat, kellogg, kellogg's honey crunch corn flakes
cereals ready-to-eat, kellogg, kellogg's honey smacks
cereals ready-to-eat, kellogg, kellogg's low fat granola with raisins
cereals ready-to-eat, kellogg, kellogg's low fat granola without raisins
cereals ready-to-eat, kellogg, kellogg's marshmallow froot loops
cereals ready-to-eat, kellogg, kellogg's mini-wheats, unfrosted bite size
cereals ready-to-eat, kellogg, kellogg's mueslix
cereals ready-to-eat, kellogg, kellogg's product 19
cereals ready-to-eat, kellogg, kellogg's raisin bran
cereals ready-to-eat, kellogg, kellogg's raisin bran with cranberries
cereals ready-to-eat, kellogg, kellogg's raisin bran, cinnamon almond
cereals ready-to-eat, kellogg, kellogg's rice krispies
cereals ready-to-eat, kellogg, kellogg's rice krispies treats cereal
cereals ready-to-eat, kellogg, kellogg's smart start strong heart antioxidants cereal
cereals ready-to-eat, kellogg, kellogg's special k
cereals ready-to-eat, kellogg, kellogg's special k blueberry
cereals ready-to-eat, kellogg, kellogg's special k chocolatey strawberry
cereals ready-to-eat, kellogg, kellogg's special k low fat granola
cereals ready-to-eat, kellogg, kellogg's special k multi-grain
cereals ready-to-eat, kellogg, kellogg's special k red berries
cereals ready-to-eat, kellogg, kellogg's special k, cinnamon pecan
cereals ready-to-eat, kellogg, kellogg's, raisin bran crunch
cereals ready-to-eat, kellogg, special k, fruit & yogurt
cereals ready-to-eat, malt-o-meal, apple zings
cereals ready-to-eat, malt-o-meal, berry colossal crunch
cereals ready-to-eat, malt-o-meal, blueberry muffin tops cereal
cereals ready-to-eat, malt-o-meal, chocolate marshmallow mateys
cereals ready-to-eat, malt-o-meal, cinnamon toasters
cereals ready-to-eat, malt-o-meal, coco-roos
cereals ready-to-eat, malt-o-meal, cocoa dyno-bites
cereals ready-to-eat, malt-o-meal, colossal crunch
cereals ready-to-eat, malt-o-meal, corn bursts
cereals ready-to-eat, malt-o-meal, crispy rice
cereals ready-to-eat, malt-o-meal, frosted flakes
cereals ready-to-eat, malt-o-meal, frosted mini spooners
cereals ready-to-eat, malt-o-meal, fruity dyno-bites
cereals ready-to-eat, malt-o-meal, golden puffs
cereals ready-to-eat, malt-o-meal, honey buzzers
cereals ready-to-eat, malt-o-meal, honey graham squares
cereals ready-to-eat, malt-o-meal, honey nut scooters
cereals ready-to-eat, malt-o-meal, marshmallow mateys
cereals ready-to-eat, malt-o-meal, oat blenders with honey
cereals ready-to-eat, malt-o-meal, oat blenders with honey & almonds
cereals ready-to-eat, malt-o-meal, raisin bran cereal
cereals ready-to-eat, malt-o-meal, tootie fruities
cereals ready-to-eat, mom's best, honey nut toasty o's
cereals ready-to-eat, mom's best, sweetened wheat-fuls
cereals ready-to-eat, nature's path, organic flax plus flakes
cereals ready-to-eat, nature's path, organic flax plus, pumpkin granola
cereals ready-to-eat, oat bran flakes, health valley
cereals ready-to-eat, post bran flakes
cereals ready-to-eat, post great grains banana nut crunch
cereals ready-to-eat, post great grains cranberry almond crunch
cereals ready-to-eat, post honey bunches of oats with cinnamon bunches
cereals ready-to-eat, post raisin bran cereal
cereals ready-to-eat, post selects blueberry morning
cereals ready-to-eat, post selects maple pecan crunch
cereals ready-to-eat, post, alpha-bits
cereals ready-to-eat, post, cocoa pebbles
cereals ready-to-eat, post, fruity pebbles
cereals ready-to-eat, post, golden crisp
cereals ready-to-eat, post, grape-nuts cereal
cereals ready-to-eat, post, grape-nuts flakes
cereals ready-to-eat, post, great grains crunchy pecan cereal
cereals ready-to-eat, post, great grains, raisin, date & pecan
cereals ready-to-eat, post, honey bunches of oats with vanilla bunches
cereals ready-to-eat, post, honey bunches of oats, honey roasted
cereals ready-to-eat, post, honey bunches of oats, pecan bunches
cereals ready-to-eat, post, honey bunches of oats, with almonds
cereals ready-to-eat, post, honey bunches of oats, with real strawberries
cereals ready-to-eat, post, honey nut shredded wheat
cereals ready-to-eat, post, honeycomb cereal
cereals ready-to-eat, post, shredded wheat n' bran, spoon-size
cereals ready-to-eat, post, shredded wheat, lightly frosted, spoon-size
cereals ready-to-eat, post, shredded wheat, original big biscuit
cereals ready-to-eat, post, shredded wheat, original spoon-size
cereals ready-to-eat, post, waffle crisp
cereals ready-to-eat, quaker oatmeal squares, golden maple
cereals ready-to-eat, quaker whole hearts oat cereal
cereals ready-to-eat, quaker, 100% natural granola, oats, wheat and honey
cereals ready-to-eat, quaker, cap'n crunch
cereals ready-to-eat, quaker, cap'n crunch with crunchberries
cereals ready-to-eat, quaker, cap'n crunch's halloween crunch
cereals ready-to-eat, quaker, cap'n crunch's oops! all berries cereal
cereals ready-to-eat, quaker, cap'n crunch's peanut butter crunch
cereals ready-to-eat, quaker, christmas crunch
cereals ready-to-eat, quaker, honey graham oh!s
cereals ready-to-eat, quaker, king vitaman
cereals ready-to-eat, quaker, low fat 100% natural granola with raisins
cereals ready-to-eat, quaker, maple brown sugar life cereal
cereals ready-to-eat, quaker, mother's cinnamon oat crunch
cereals ready-to-eat, quaker, mother's cocoa bumpers
cereals ready-to-eat, quaker, mother's graham bumpers
cereals ready-to-eat, quaker, mother's peanut butter bumpers cereal
cereals ready-to-eat, quaker, mother's toasted oat bran cereal
cereals ready-to-eat, quaker, natural granola apple cranberry almond
cereals ready-to-eat, quaker, oatmeal squares
cereals ready-to-eat, quaker, oatmeal squares, cinnamon
cereals ready-to-eat, quaker, quaker 100% natural granola with oats, wheat, honey, and raisins
cereals ready-to-eat, quaker, quaker crunchy bran
cereals ready-to-eat, quaker, quaker honey graham life cereal
cereals ready-to-eat, quaker, quaker oat cinnamon life
cereals ready-to-eat, quaker, quaker oat life, plain
cereals ready-to-eat, quaker, quaker puffed rice
cereals ready-to-eat, quaker, quaker puffed wheat
cereals ready-to-eat, quaker, shredded wheat, bagged cereal
cereals ready-to-eat, quaker, sweet crunch/quisp
cereals ready-to-eat, quaker, toasted multigrain crisps
cereals ready-to-eat, ralston corn biscuits
cereals ready-to-eat, ralston corn flakes
cereals ready-to-eat, ralston crisp rice
cereals ready-to-eat, ralston crispy hexagons
cereals ready-to-eat, ralston enriched wheat bran flakes
cereals ready-to-eat, ralston tasteeos
cereals ready-to-eat, rice, puffed, fortified
cereals ready-to-eat, sun country, kretschmer honey crunch wheat germ
cereals ready-to-eat, sun country, kretschmer toasted wheat bran
cereals ready-to-eat, sun country, kretschmer wheat germ, regular
cereals ready-to-eat, uncle sam cereal
cereals ready-to-eat, usda commodity corn and rice (includes all commodity brands)
cereals ready-to-eat, usda commodity rice crisps (includes all commodity brands)
cereals ready-to-eat, weetabix whole grain cereal
cereals ready-to-eat, wheat and bran, presweetened with nuts and fruits
cereals ready-to-eat, wheat germ, toasted, plain
cereals ready-to-eat, wheat, puffed, fortified
cereals, corn grits, white, regular and quick, enriched, cooked with water, with salt
cereals, corn grits, white, regular and quick, enriched, cooked with water, without salt
cereals, corn grits, white, regular and quick, enriched, dry
cereals, corn grits, yellow, regular and quick, enriched, cooked with water, without salt
cereals, corn grits, yellow, regular and quick, enriched, dry
cereals, corn grits, yellow, regular and quick, unenriched, dry
cereals, corn grits, yellow, regular, quick, enriched, cooked with water, with salt
cereals, cream of rice, cooked with water, with salt
cereals, cream of rice, cooked with water, without salt
cereals, cream of rice, dry
cereals, cream of wheat, 1 minute cook time, cooked with water, microwaved, without salt
cereals, cream of wheat, 1 minute cook time, cooked with water, stove-top, without salt
cereals, cream of wheat, 1 minute cook time, dry
cereals, cream of wheat, 2 1/2 minute cook time, cooked with water, microwaved, without salt
cereals, cream of wheat, 2 1/2 minute cook time, cooked with water, stove-top, without salt
cereals, cream of wheat, 2 1/2 minute cook time, dry
cereals, cream of wheat, instant, dry
cereals, cream of wheat, instant, prepared with water, without salt
cereals, cream of wheat, regular (10 minute), cooked with water, with salt
cereals, cream of wheat, regular (10 minute), cooked with water, without salt
cereals, cream of wheat, regular, 10 minute cooking, dry
cereals, farina, enriched, assorted brands including cream of wheat, quick (1-3 minutes), cooked with water, without salt
cereals, farina, enriched, assorted brands including cream of wheat, quick (1-3 minutes), dry
cereals, farina, enriched, cooked with water, with salt
cereals, farina, enriched, cooked with water, without salt
cereals, farina, unenriched, dry
cereals, kashi go lean hot cereal, creamy truly vanilla, dry
cereals, kashi go lean hot cereal, hearty honey & cinnamon, dry
cereals, kashi heart to heart, instant oatmeal, apple cinnamon, dry
cereals, kashi heart to heart, instant oatmeal, golden brown maple, dry
cereals, kellogg's special k nourish, cinnamon raisin pecan, dry
cereals, kellogg's special k nourish, cranberry almond, dry
cereals, kellogg's special k nourish, maple brown sugar crunch, dry
cereals, malt-o-meal, chocolate, dry
cereals, malt-o-meal, chocolate, prepared with water, without salt
cereals, malt-o-meal, farina hot wheat cereal, dry
cereals, malt-o-meal, maple & brown sugar hot wheat cereal, dry
cereals, malt-o-meal, original, plain, dry
cereals, malt-o-meal, original, plain, prepared with water, without salt
cereals, oat bran, quaker, quaker/mother's oat bran, prepared with water, salt
cereals, oats, instant, fortified, maple and brown sugar, dry
cereals, oats, instant, fortified, plain, dry
cereals, oats, instant, fortified, plain, prepared with water (boiling water added or microwaved)
cereals, oats, instant, fortified, with cinnamon and spice, dry
cereals, oats, instant, fortified, with cinnamon and spice, prepared with water
cereals, oats, instant, fortified, with raisins and spice, dry
cereals, oats, instant, fortified, with raisins and spice, prepared with water
cereals, oats, regular and quick and instant, unenriched, cooked with water (includes boiling and microwaving), with salt
cereals, oats, regular and quick, not fortified, dry
cereals, oats, regular and quick, unenriched, cooked with water (includes boiling and microwaving), without salt
cereals, quaker, corn grits, instant, cheddar cheese flavor, dry
cereals, quaker, corn grits, instant, plain, dry
cereals, quaker, corn grits, instant, plain, prepared (microwaved or boiling water added), without salt
cereals, quaker, hominy grits, white, quick, dry
cereals, quaker, hominy grits, white, regular, dry
cereals, quaker, instant grits product with american cheese flavor, dry
cereals, quaker, instant grits, butter flavor, dry
cereals, quaker, instant grits, country bacon flavor, dry
cereals, quaker, instant grits, ham 'n' cheese flavor, dry
cereals, quaker, instant grits, redeye gravy & country ham flavor, dry
cereals, quaker, instant oatmeal organic, regular
cereals, quaker, instant oatmeal, apple and cinnamon, reduced sugar
cereals, quaker, instant oatmeal, apples and cinnamon, dry
cereals, quaker, instant oatmeal, banana bread, dry
cereals, quaker, instant oatmeal, cinnamon spice, reduced sugar
cereals, quaker, instant oatmeal, cinnamon swirl, high fiber
cereals, quaker, instant oatmeal, cinnamon-spice, dry
cereals, quaker, instant oatmeal, dinosaur eggs, brown sugar, dry
cereals, quaker, instant oatmeal, fruit and cream variety, dry
cereals, quaker, instant oatmeal, fruit and cream, variety of flavors, reduced sugar
cereals, quaker, instant oatmeal, maple and brown sugar, dry
cereals, quaker, instant oatmeal, raisin and spice, dry
cereals, quaker, instant oatmeal, raisins, dates and walnuts, dry
cereals, quaker, instant oatmeal, weight control, cinnamon
cereals, quaker, oat bran, quaker/mother's oat bran, dry
cereals, quaker, oat bran, quaker/mother's oat bran, prepared with water, no salt
cereals, quaker, oatmeal, real medleys, apple walnut, dry
cereals, quaker, oatmeal, real medleys, blueberry hazelnut, dry
cereals, quaker, oatmeal, real medleys, cherry pistachio, dry
cereals, quaker, oatmeal, real medleys, peach almond, dry
cereals, quaker, oatmeal, real medleys, summer berry, dry
cereals, quaker, quaker multigrain oatmeal, dry
cereals, quaker, quaker multigrain oatmeal, prepared with water, no salt
cereals, quaker, quaker multigrain oatmeal, prepared with water, salt
cereals, quaker, quick oats with iron, dry
cereals, quaker, quick oats, dry
cereals, quaker, weight control instant oatmeal, banana bread
cereals, quaker, weight control instant oatmeal, maple and brown sugar
cereals, quaker, whole wheat natural cereal, dry
cereals, ready-to-eat, malt-o-meal, blueberry mini spooners
cereals, wheatena, cooked with water
cereals, wheatena, cooked with water, with salt
cereals, wheatena, dry
cereals, whole wheat hot natural cereal, cooked with water, with salt
cereals, whole wheat hot natural cereal, cooked with water, without salt
cereals, whole wheat hot natural cereal, dry
chard, swiss, cooked, boiled, drained, with salt
chard, swiss, cooked, boiled, drained, without salt
chard, swiss, raw
chayote, fruit, cooked, boiled, drained, with salt
chayote, fruit, cooked, boiled, drained, without salt
chayote, fruit, raw
cheese food, cold pack, american
cheese food, pasteurized process, american, imitation, without added vitamin d
cheese food, pasteurized process, american, vitamin d fortified
cheese food, pasteurized process, american, without added vitamin d
cheese food, pasteurized process, swiss
cheese product, pasteurized process, american, reduced fat, fortified with vitamin d
cheese product, pasteurized process, american, vitamin d fortified
cheese product, pasteurized process, cheddar, reduced fat
cheese puffs and twists, corn based, baked, low fat
cheese sauce, prepared from recipe
cheese spread, american or cheddar cheese base, reduced fat
cheese spread, cream cheese base
cheese spread, pasteurized process, american
cheese substitute, mozzarella
cheese, american cheddar, imitation
cheese, american, nonfat or fat free
cheese, blue
cheese, brick
cheese, brie
cheese, camembert
cheese, caraway
cheese, cheddar
cheese, cheddar, nonfat or fat free
cheese, cheddar, reduced fat
cheese, cheddar, sharp, sliced
cheese, cheshire
cheese, colby
cheese, cottage, creamed, large or small curd
cheese, cottage, creamed, with fruit
cheese, cottage, lowfat, 1% milkfat
cheese, cottage, lowfat, 1% milkfat, lactose reduced
cheese, cottage, lowfat, 1% milkfat, no sodium added
cheese, cottage, lowfat, 1% milkfat, with vegetables
cheese, cottage, lowfat, 2% milkfat
cheese, cottage, nonfat, uncreamed, dry, large or small curd
cheese, cottage, with vegetables
cheese, cream
cheese, cream, fat free
cheese, cream, low fat
cheese, dry white, queso seco
cheese, edam
cheese, feta
cheese, fontina
cheese, fresh, queso fresco
cheese, gjetost
cheese, goat, hard type
cheese, goat, semisoft type
cheese, goat, soft type
cheese, gouda
cheese, gruyere
cheese, limburger
cheese, low fat, cheddar or colby
cheese, low-sodium, cheddar or colby
cheese, mexican blend
cheese, mexican, blend, reduced fat
cheese, mexican, queso anejo
cheese, mexican, queso asadero
cheese, mexican, queso chihuahua
cheese, mexican, queso cotija
cheese, monterey
cheese, monterey, low fat
cheese, mozzarella, low moisture, part-skim
cheese, mozzarella, low moisture, part-skim, shredded
cheese, mozzarella, low sodium
cheese, mozzarella, nonfat
cheese, mozzarella, part skim milk
cheese, mozzarella, whole milk
cheese, mozzarella, whole milk, low moisture
cheese, muenster
cheese, muenster, low fat
cheese, neufchatel
cheese, parmesan, dry grated, reduced fat
cheese, parmesan, grated
cheese, parmesan, hard
cheese, parmesan, low sodium
cheese, parmesan, shredded
cheese, pasteurized process, american, fortified with vitamin d
cheese, pasteurized process, american, low fat
cheese, pasteurized process, american, without added vitamin d
cheese, pasteurized process, cheddar or american, fat-free
cheese, pasteurized process, cheddar or american, low sodium
cheese, pasteurized process, pimento
cheese, pasteurized process, swiss
cheese, pasteurized process, swiss, low fat
cheese, port de salut
cheese, provolone
cheese, provolone, reduced fat
cheese, ricotta, part skim milk
cheese, ricotta, whole milk
cheese, romano
cheese, roquefort
cheese, swiss
cheese, swiss, low fat
cheese, swiss, low sodium
cheese, swiss, nonfat or fat free
cheese, tilsit
cheese, white, queso blanco
cheesecake commercially prepared
cheesecake prepared from mix, no-bake type
cheesefurter, cheese smokie, pork, beef
cherimoya, raw
cherries, sour, canned, water pack, drained
cherries, sour, red, canned, extra heavy syrup pack, solids and liquids
cherries, sour, red, canned, heavy syrup pack, solids and liquids
cherries, sour, red, canned, light syrup pack, solids and liquids
cherries, sour, red, canned, water pack, solids and liquids (includes usda commodity red tart cherries, canned)
cherries, sour, red, frozen, unsweetened
cherries, sour, red, raw
cherries, sweet, canned, extra heavy syrup pack, solids and liquids
cherries, sweet, canned, juice pack, solids and liquids
cherries, sweet, canned, light syrup pack, solids and liquids
cherries, sweet, canned, pitted, heavy syrup pack, solids and liquids
cherries, sweet, canned, pitted, heavy syrup, drained
cherries, sweet, canned, water pack, solids and liquids
cherries, sweet, frozen, sweetened
cherries, sweet, raw
cherries, tart, dried, sweetened
chewing gum
chewing gum, sugarless
chick-fil-a, chick-n-strips
chick-fil-a, chicken sandwich
chick-fil-a, hash browns
chicken breast tenders, breaded, cooked, microwaved
chicken breast tenders, breaded, uncooked
chicken breast, deli, rotisserie seasoned, sliced, prepackaged
chicken breast, fat-free, mesquite flavor, sliced
chicken breast, oven-roasted, fat-free, sliced
chicken patty, frozen, cooked
chicken patty, frozen, uncooked
chicken pot pie, frozen entree, prepared
chicken spread
chicken tenders, breaded, frozen, prepared
chicken, broiler or fryers, breast, skinless, boneless, meat only, cooked, braised
chicken, broiler or fryers, breast, skinless, boneless, meat only, cooked, grilled
chicken, broiler or fryers, breast, skinless, boneless, meat only, raw
chicken, broiler or fryers, breast, skinless, boneless, meat only, with added solution, cooked, braised
chicken, broiler or fryers, breast, skinless, boneless, meat only, with added solution, cooked, grilled
chicken, broiler, rotisserie, bbq, back meat and skin
chicken, broiler, rotisserie, bbq, back meat only
chicken, broiler, rotisserie, bbq, breast meat and skin
chicken, broiler, rotisserie, bbq, breast meat only
chicken, broiler, rotisserie, bbq, drumstick meat and skin
chicken, broiler, rotisserie, bbq, drumstick, meat only
chicken, broiler, rotisserie, bbq, skin
chicken, broiler, rotisserie, bbq, thigh meat and skin
chicken, broiler, rotisserie, bbq, thigh, meat only
chicken, broiler, rotisserie, bbq, wing meat and skin
chicken, broiler, rotisserie, bbq, wing, meat only
chicken, broilers or fryers, back, meat and skin, cooked, fried, batter
chicken, broilers or fryers, back, meat and skin, cooked, fried, flour
chicken, broilers or fryers, back, meat and skin, cooked, roasted
chicken, broilers or fryers, back, meat and skin, cooked, rotisserie, original seasoning
chicken, broilers or fryers, back, meat and skin, cooked, stewed
chicken, broilers or fryers, back, meat and skin, raw
chicken, broilers or fryers, back, meat only, cooked, fried
chicken, broilers or fryers, back, meat only, cooked, roasted
chicken, broilers or fryers, back, meat only, cooked, rotisserie, original seasoning
chicken, broilers or fryers, back, meat only, cooked, stewed
chicken, broilers or fryers, back, meat only, raw
chicken, broilers or fryers, breast, meat and skin, cooked, fried, batter
chicken, broilers or fryers, breast, meat and skin, cooked, fried, flour
chicken, broilers or fryers, breast, meat and skin, cooked, roasted
chicken, broilers or fryers, breast, meat and skin, cooked, rotisserie, original seasoning
chicken, broilers or fryers, breast, meat and skin, cooked, stewed
chicken, broilers or fryers, breast, meat and skin, raw
chicken, broilers or fryers, breast, meat only, cooked, fried
chicken, broilers or fryers, breast, meat only, cooked, roasted
chicken, broilers or fryers, breast, meat only, cooked, rotisserie, original seasoning
chicken, broilers or fryers, breast, meat only, cooked, stewed
chicken, broilers or fryers, breast, skinless, boneless, meat only, with added solution, raw
chicken, broilers or fryers, dark meat, drumstick, meat and skin, cooked, braised
chicken, broilers or fryers, dark meat, drumstick, meat only, cooked, braised
chicken, broilers or fryers, dark meat, drumstick, meat only, cooked, roasted
chicken, broilers or fryers, dark meat, drumstick, meat only, raw
chicken, broilers or fryers, dark meat, meat and skin, cooked, fried, batter
chicken, broilers or fryers, dark meat, meat and skin, cooked, fried, flour
chicken, broilers or fryers, dark meat, meat and skin, cooked, roasted
chicken, broilers or fryers, dark meat, meat and skin, cooked, stewed
chicken, broilers or fryers, dark meat, meat and skin, raw
chicken, broilers or fryers, dark meat, meat only, cooked, fried
chicken, broilers or fryers, dark meat, meat only, cooked, roasted
chicken, broilers or fryers, dark meat, meat only, cooked, stewed
chicken, broilers or fryers, dark meat, meat only, raw
chicken, broilers or fryers, dark meat, thigh, meat and skin, cooked, braised
chicken, broilers or fryers, dark meat, thigh, meat only, cooked, braised
chicken, broilers or fryers, dark meat, thigh, meat only, raw
chicken, broilers or fryers, drumstick, meat and skin, cooked, fried, batter
chicken, broilers or fryers, drumstick, meat and skin, cooked, fried, flour
chicken, broilers or fryers, drumstick, meat and skin, cooked, roasted
chicken, broilers or fryers, drumstick, meat and skin, cooked, rotisserie, original seasoning
chicken, broilers or fryers, drumstick, meat and skin, cooked, stewed
chicken, broilers or fryers, drumstick, meat and skin, raw
chicken, broilers or fryers, drumstick, meat only, cooked, fried
chicken, broilers or fryers, drumstick, meat only, cooked, rotisserie, original seasoning
chicken, broilers or fryers, drumstick, meat only, cooked, stewed
chicken, broilers or fryers, giblets, cooked, fried
chicken, broilers or fryers, giblets, cooked, simmered
chicken, broilers or fryers, giblets, raw
chicken, broilers or fryers, leg, meat and skin, cooked, fried, batter
chicken, broilers or fryers, leg, meat and skin, cooked, fried, flour
chicken, broilers or fryers, leg, meat and skin, cooked, roasted
chicken, broilers or fryers, leg, meat and skin, cooked, stewed
chicken, broilers or fryers, leg, meat and skin, raw
chicken, broilers or fryers, leg, meat only, cooked, fried
chicken, broilers or fryers, leg, meat only, cooked, roasted
chicken, broilers or fryers, leg, meat only, cooked, stewed
chicken, broilers or fryers, leg, meat only, raw
chicken, broilers or fryers, light meat, meat and skin, cooked, fried, batter
chicken, broilers or fryers, light meat, meat and skin, cooked, fried, flour
chicken, broilers or fryers, light meat, meat and skin, cooked, roasted
chicken, broilers or fryers, light meat, meat and skin, cooked, stewed
chicken, broilers or fryers, light meat, meat and skin, raw
chicken, broilers or fryers, light meat, meat only, cooked, fried
chicken, broilers or fryers, light meat, meat only, cooked, roasted
chicken, broilers or fryers, light meat, meat only, cooked, stewed
chicken, broilers or fryers, light meat, meat only, raw
chicken, broilers or fryers, meat and skin and giblets and neck, cooked, fried, batter
chicken, broilers or fryers, meat and skin and giblets and neck, cooked, fried, flour
chicken, broilers or fryers, meat and skin and giblets and neck, raw
chicken, broilers or fryers, meat and skin and giblets and neck, roasted
chicken, broilers or fryers, meat and skin and giblets and neck, stewed
chicken, broilers or fryers, meat and skin, cooked, fried, batter
chicken, broilers or fryers, meat and skin, cooked, fried, flour
chicken, broilers or fryers, meat and skin, cooked, roasted
chicken, broilers or fryers, meat and skin, cooked, stewed
chicken, broilers or fryers, meat and skin, raw
chicken, broilers or fryers, meat only, cooked, fried
chicken, broilers or fryers, meat only, raw
chicken, broilers or fryers, meat only, roasted
chicken, broilers or fryers, meat only, stewed
chicken, broilers or fryers, neck, meat and skin, cooked simmered
chicken, broilers or fryers, neck, meat and skin, cooked, fried, batter
chicken, broilers or fryers, neck, meat and skin, cooked, fried, flour
chicken, broilers or fryers, neck, meat and skin, raw
chicken, broilers or fryers, neck, meat only, cooked, fried
chicken, broilers or fryers, neck, meat only, cooked, simmered
chicken, broilers or fryers, neck, meat only, raw
chicken, broilers or fryers, separable fat, raw
chicken, broilers or fryers, skin only, cooked, fried, batter
chicken, broilers or fryers, skin only, cooked, fried, flour
chicken, broilers or fryers, skin only, cooked, roasted
chicken, broilers or fryers, skin only, cooked, rotisserie, original seasoning
chicken, broilers or fryers, skin only, cooked, stewed
chicken, broilers or fryers, skin only, raw
chicken, broilers or fryers, thigh, meat and skin, cooked, fried, batter
chicken, broilers or fryers, thigh, meat and skin, cooked, fried, flour
chicken, broilers or fryers, thigh, meat and skin, cooked, roasted
chicken, broilers or fryers, thigh, meat and skin, cooked, rotisserie, original seasoning
chicken, broilers or fryers, thigh, meat and skin, cooked, stewed
chicken, broilers or fryers, thigh, meat and skin, raw
chicken, broilers or fryers, thigh, meat only, cooked, fried
chicken, broilers or fryers, thigh, meat only, cooked, roasted
chicken, broilers or fryers, thigh, meat only, cooked, rotisserie, original seasoning
chicken, broilers or fryers, thigh, meat only, cooked, stewed
chicken, broilers or fryers, wing, meat and skin, cooked, fried, batter
chicken, broilers or fryers, wing, meat and skin, cooked, fried, flour
chicken, broilers or fryers, wing, meat and skin, cooked, roasted
chicken, broilers or fryers, wing, meat and skin, cooked, rotisserie, original seasoning
chicken, broilers or fryers, wing, meat and skin, cooked, stewed
chicken, broilers or fryers, wing, meat and skin, raw
chicken, broilers or fryers, wing, meat only, cooked, fried
chicken, broilers or fryers, wing, meat only, cooked, roasted
chicken, broilers or fryers, wing, meat only, cooked, rotisserie, original seasoning
chicken, broilers or fryers, wing, meat only, cooked, stewed
chicken, broilers or fryers, wing, meat only, raw
chicken, canned, meat only, with broth
chicken, canned, no broth
chicken, capons, giblets, cooked, simmered
chicken, capons, giblets, raw
chicken, capons, meat and skin and giblets and neck, cooked, roasted
chicken, capons, meat and skin and giblets and neck, raw
chicken, capons, meat and skin, cooked, roasted
chicken, capons, meat and skin, raw
chicken, cornish game hens, meat and skin, cooked, roasted
chicken, cornish game hens, meat and skin, raw
chicken, cornish game hens, meat only, cooked, roasted
chicken, cornish game hens, meat only, raw
chicken, dark meat, drumstick, meat and skin, with added solution, cooked, braised
chicken, dark meat, drumstick, meat and skin, with added solution, cooked, roasted
chicken, dark meat, drumstick, meat and skin, with added solution, raw
chicken, dark meat, drumstick, meat only, with added solution, cooked, braised
chicken, dark meat, drumstick, meat only, with added solution, cooked, roasted
chicken, dark meat, drumstick, meat only, with added solution, raw
chicken, dark meat, thigh, meat and skin, with added solution, cooked, braised
chicken, dark meat, thigh, meat and skin, with added solution, cooked, roasted
chicken, dark meat, thigh, meat and skin, with added solution, raw
chicken, dark meat, thigh, meat only, with added solution, cooked, braised
chicken, dark meat, thigh, meat only, with added solution, cooked, roasted
chicken, dark meat, thigh, meat only, with added solution, raw
chicken, feet, boiled
chicken, gizzard, all classes, cooked, simmered
chicken, gizzard, all classes, raw
chicken, ground, crumbles, cooked, pan-browned
chicken, ground, raw
chicken, heart, all classes, cooked, simmered
chicken, heart, all classes, raw
chicken, liver, all classes, cooked, pan-fried
chicken, liver, all classes, cooked, simmered
chicken, liver, all classes, raw
chicken, meatless
chicken, meatless, breaded, fried
chicken, nuggets, dark and white meat, precooked, frozen, not reheated
chicken, nuggets, white meat, precooked, frozen, not reheated
chicken, roasting, dark meat, meat only, cooked, roasted
chicken, roasting, dark meat, meat only, raw
chicken, roasting, giblets, cooked, simmered
chicken, roasting, giblets, raw
chicken, roasting, light meat, meat only, cooked, roasted
chicken, roasting, light meat, meat only, raw
chicken, roasting, meat and skin and giblets and neck, cooked, roasted
chicken, roasting, meat and skin and giblets and neck, raw
chicken, roasting, meat and skin, cooked, roasted
chicken, roasting, meat only, cooked, roasted
chicken, roasting, meat only, raw
chicken, skin (drumsticks and thighs), cooked, braised
chicken, skin (drumsticks and thighs), cooked, roasted
chicken, skin (drumsticks and thighs), raw
chicken, skin (drumsticks and thighs), with added solution, cooked, braised
chicken, skin (drumsticks and thighs), with added solution, cooked, roasted
chicken, skin (drumsticks and thighs), with added solution, raw
chicken, stewing, dark meat, meat only, cooked, stewed
chicken, stewing, dark meat, meat only, raw
chicken, stewing, giblets, cooked, simmered
chicken, stewing, giblets, raw
chicken, stewing, light meat, meat only, cooked, stewed
chicken, stewing, light meat, meat only, raw
chicken, stewing, meat and skin, and giblets and neck, cooked, stewed
chicken, stewing, meat and skin, and giblets and neck, raw
chicken, stewing, meat and skin, cooked, stewed
chicken, stewing, meat and skin, raw
chicken, stewing, meat only, cooked, stewed
chicken, stewing, meat only, raw
chicken, thighs, frozen, breaded, reheated
chicken, wing, frozen, glazed, barbecue flavored
chicken, wing, frozen, glazed, barbecue flavored, heated (conventional oven)
chicken, wing, frozen, glazed, barbecue flavored, heated (microwave)
chickpea flour (besan)
chickpeas (garbanzo beans, bengal gram), mature seeds, canned, drained solids
chickpeas (garbanzo beans, bengal gram), mature seeds, canned, drained, rinsed in tap water
chickpeas (garbanzo beans, bengal gram), mature seeds, canned, solids and liquids
chickpeas (garbanzo beans, bengal gram), mature seeds, canned, solids and liquids, low sodium
chickpeas (garbanzo beans, bengal gram), mature seeds, cooked, boiled, with salt
chickpeas (garbanzo beans, bengal gram), mature seeds, cooked, boiled, without salt
chickpeas (garbanzo beans, bengal gram), mature seeds, raw
chicory greens, raw
chicory roots, raw
chicory, witloof, raw
chilchen (red berry beverage) (navajo)
child formula, abbott nutrition, pediasure, ready-to-feed
child formula, abbott nutrition, pediasure, ready-to-feed, with iron and fiber
child formula, mead johnson, portagen, with iron, powder, not reconstituted
child formula, mead johnson, portagen, with iron, prepared from powder
chili con carne with beans, canned entree
chili with beans, canned
chili with beans, microwavable bowls
chili, no beans, canned entree
chiton, leathery, gumboots (alaska native)
chives, freeze-dried
chives, raw
chocolate, dark, 45- 59% cacao solids
chocolate, dark, 60-69% cacao solids
chocolate, dark, 70-85% cacao solids
chocolate-flavored hazelnut spread
chokecherries, raw, pitted (northern plains indians)
chokecherries, raw, pitted (shoshone bannock)
chorizo, pork and beef
chrysanthemum leaves, raw
chrysanthemum, garland, cooked, boiled, drained, with salt
chrysanthemum, garland, cooked, boiled, drained, without salt
chrysanthemum, garland, raw
cinnamon buns, frosted (includes honey buns)
clementines, raw
clif z bar
cloudberries, raw (alaska native)
cockles, raw (alaska native)
cocoa mix, nestle, rich chocolate hot cocoa mix
cocoa, dry powder, hi-fat or breakfast, plain
cocoa, dry powder, hi-fat or breakfast, processed with alkali
cocoa, dry powder, unsweetened
cocoa, dry powder, unsweetened, hershey's european style cocoa
cocoa, dry powder, unsweetened, processed with alkali
coffeecake, cheese
coffeecake, cinnamon with crumb topping, commercially prepared, enriched
coffeecake, cinnamon with crumb topping, commercially prepared, unenriched
coffeecake, cinnamon with crumb topping, dry mix
coffeecake, cinnamon with crumb topping, dry mix, prepared
coffeecake, creme-filled with chocolate frosting
coffeecake, fruit
collards, cooked, boiled, drained, with salt
collards, cooked, boiled, drained, without salt
collards, frozen, chopped, cooked, boiled, drained, with salt
collards, frozen, chopped, cooked, boiled, drained, without salt
collards, frozen, chopped, unprepared
collards, raw
continental mills, krusteaz almond poppyseed muffin mix, artificially flavored, dry
cookie, butter or sugar, with chocolate icing or filling
cookie, chocolate, with icing or coating
cookie, vanilla with caramel, coconut, and chocolate coating
cookie, with peanut butter filling, chocolate-coated
cookies, animal crackers (includes arrowroot, tea biscuits)
cookies, animal, with frosting or icing
cookies, brownies, commercially prepared
cookies, brownies, commercially prepared, reduced fat, with added fiber
cookies, brownies, dry mix, regular
cookies, brownies, dry mix, sugar free
cookies, brownies, prepared from recipe
cookies, butter, commercially prepared, enriched
cookies, butter, commercially prepared, unenriched
cookies, chocolate chip sandwich, with creme filling
cookies, chocolate chip, commercially prepared, regular, higher fat, enriched
cookies, chocolate chip, commercially prepared, regular, higher fat, unenriched
cookies, chocolate chip, commercially prepared, regular, lower fat
cookies, chocolate chip, commercially prepared, soft-type
cookies, chocolate chip, commercially prepared, special dietary
cookies, chocolate chip, dry mix
cookies, chocolate chip, prepared from recipe, made with butter
cookies, chocolate chip, prepared from recipe, made with margarine
cookies, chocolate chip, refrigerated dough
cookies, chocolate chip, refrigerated dough, baked
cookies, chocolate cream covered biscuit sticks
cookies, chocolate sandwich, with creme filling, reduced fat
cookies, chocolate sandwich, with creme filling, regular
cookies, chocolate sandwich, with creme filling, regular, chocolate-coated
cookies, chocolate sandwich, with creme filling, special dietary
cookies, chocolate sandwich, with extra creme filling
cookies, chocolate wafers
cookies, chocolate, made with rice cereal
cookies, coconut macaroon
cookies, fig bars
cookies, fortune
cookies, fudge, cake-type (includes trolley cakes)
cookies, gingersnaps
cookies, gluten-free, chocolate sandwich, with creme filling
cookies, gluten-free, chocolate wafer
cookies, gluten-free, lemon wafer
cookies, gluten-free, vanilla sandwich, with creme filling
cookies, graham crackers, chocolate-coated
cookies, graham crackers, plain or honey (includes cinnamon)
cookies, graham crackers, plain or honey, lowfat
cookies, ladyfingers, with lemon juice and rind
cookies, ladyfingers, without lemon juice and rind
cookies, marie biscuit
cookies, marshmallow, chocolate-coated (includes marshmallow pies)
cookies, marshmallow, with rice cereal and chocolate chips
cookies, molasses
cookies, oatmeal sandwich, with creme filling
cookies, oatmeal, commercially prepared, regular
cookies, oatmeal, commercially prepared, soft-type
cookies, oatmeal, commercially prepared, special dietary
cookies, oatmeal, dry mix
cookies, oatmeal, prepared from recipe, with raisins
cookies, oatmeal, prepared from recipe, without raisins
cookies, oatmeal, reduced fat
cookies, oatmeal, refrigerated dough
cookies, oatmeal, refrigerated dough, baked
cookies, peanut butter sandwich, regular
cookies, peanut butter sandwich, special dietary
cookies, peanut butter, commercially prepared, regular
cookies, peanut butter, commercially prepared, soft-type
cookies, peanut butter, commercially prepared, sugar free
cookies, peanut butter, prepared from recipe
cookies, peanut butter, refrigerated dough
cookies, peanut butter, refrigerated dough, baked
cookies, raisin, soft-type
cookies, shortbread, commercially prepared, pecan
cookies, shortbread, commercially prepared, plain
cookies, shortbread, reduced fat
cookies, sugar wafer, chocolate-covered
cookies, sugar wafer, with creme filling, sugar free
cookies, sugar wafers with creme filling, regular
cookies, sugar, commercially prepared, regular (includes vanilla)
cookies, sugar, prepared from recipe, made with margarine
cookies, sugar, refrigerated dough
cookies, sugar, refrigerated dough, baked
cookies, vanilla sandwich with creme filling
cookies, vanilla sandwich with creme filling, reduced fat
cookies, vanilla wafers, higher fat
cookies, vanilla wafers, lower fat
coriander (cilantro) leaves, raw
corn bran, crude
corn dogs, frozen, prepared
corn flour, masa, enriched, white
corn flour, masa, unenriched, white
corn flour, whole-grain, blue (harina de maiz morado)
corn flour, whole-grain, white
corn flour, whole-grain, yellow
corn flour, yellow, degermed, unenriched
corn flour, yellow, masa, enriched
corn grain, white
corn grain, yellow
corn pudding, home prepared
corn with red and green peppers, canned, solids and liquids
corn, dried (navajo)
corn, dried, yellow (northern plains indians)
corn, sweet, white, canned, cream style, no salt added
corn, sweet, white, canned, cream style, regular pack
corn, sweet, white, canned, vacuum pack, no salt added
corn, sweet, white, canned, vacuum pack, regular pack
corn, sweet, white, canned, whole kernel, drained solids
corn, sweet, white, canned, whole kernel, no salt added, solids and liquids
corn, sweet, white, canned, whole kernel, regular pack, solids and liquids
corn, sweet, white, cooked, boiled, drained, with salt
corn, sweet, white, cooked, boiled, drained, without salt
corn, sweet, white, frozen, kernels cut off cob, boiled, drained, with salt
corn, sweet, white, frozen, kernels cut off cob, boiled, drained, without salt
corn, sweet, white, frozen, kernels cut off cob, unprepared
corn, sweet, white, frozen, kernels on cob, cooked, boiled, drained, with salt
corn, sweet, white, frozen, kernels on cob, cooked, boiled, drained, without salt
corn, sweet, white, frozen, kernels on cob, unprepared
corn, sweet, white, raw
corn, sweet, yellow, canned, brine pack, regular pack, solids and liquids
corn, sweet, yellow, canned, cream style, no salt added
corn, sweet, yellow, canned, cream style, regular pack
corn, sweet, yellow, canned, drained solids, rinsed with tap water
corn, sweet, yellow, canned, no salt added, solids and liquids
corn, sweet, yellow, canned, vacuum pack, no salt added
corn, sweet, yellow, canned, vacuum pack, regular pack
corn, sweet, yellow, canned, whole kernel, drained solids
corn, sweet, yellow, cooked, boiled, drained, with salt
corn, sweet, yellow, cooked, boiled, drained, without salt
corn, sweet, yellow, frozen, kernels cut off cob, boiled, drained, without salt
corn, sweet, yellow, frozen, kernels cut off cob, unprepared
corn, sweet, yellow, frozen, kernels on cob, cooked, boiled, drained, with salt
corn, sweet, yellow, frozen, kernels on cob, cooked, boiled, drained, without salt
corn, sweet, yellow, frozen, kernels on cob, unprepared
corn, sweet, yellow, frozen, kernels, cut off cob, boiled, drained, with salt
corn, sweet, yellow, raw
corn, white, steamed (navajo)
corn, yellow, whole kernel, frozen, microwaved
corned beef and potatoes in tortilla (apache)
corned beef loaf, jellied
cornmeal, blue (navajo)
cornmeal, degermed, enriched, white
cornmeal, degermed, enriched, yellow
cornmeal, degermed, unenriched, white
cornmeal, degermed, unenriched, yellow
cornmeal, white (navajo)
cornmeal, white, self-rising, bolted, plain, enriched
cornmeal, white, self-rising, bolted, with wheat flour added, enriched
cornmeal, white, self-rising, degermed, enriched
cornmeal, whole-grain, white
cornmeal, whole-grain, yellow
cornmeal, yellow (navajo)
cornmeal, yellow, self-rising, bolted, plain, enriched
cornmeal, yellow, self-rising, bolted, with wheat flour added, enriched
cornmeal, yellow, self-rising, degermed, enriched
cornsalad, raw
cornstarch
couscous, cooked
couscous, dry
cowpeas (blackeyes), immature seeds, cooked, boiled, drained, with salt
cowpeas (blackeyes), immature seeds, cooked, boiled, drained, without salt
cowpeas (blackeyes), immature seeds, frozen, cooked, boiled, drained, with salt
cowpeas (blackeyes), immature seeds, frozen, cooked, boiled, drained, without salt
cowpeas (blackeyes), immature seeds, frozen, unprepared
cowpeas (blackeyes), immature seeds, raw
cowpeas, catjang, mature seeds, cooked, boiled, with salt
cowpeas, catjang, mature seeds, cooked, boiled, without salt
cowpeas, catjang, mature seeds, raw
cowpeas, common (blackeyes, crowder, southern), mature seeds, canned with pork
cowpeas, common (blackeyes, crowder, southern), mature seeds, canned, plain
cowpeas, common (blackeyes, crowder, southern), mature seeds, cooked, boiled, with salt
cowpeas, common (blackeyes, crowder, southern), mature seeds, cooked, boiled, without salt
cowpeas, common (blackeyes, crowder, southern), mature seeds, raw
cowpeas, leafy tips, cooked, boiled, drained, with salt
cowpeas, leafy tips, cooked, boiled, drained, without salt
cowpeas, leafy tips, raw
cowpeas, young pods with seeds, cooked, boiled, drained, with salt
cowpeas, young pods with seeds, cooked, boiled, drained, without salt
cowpeas, young pods with seeds, raw
crabapples, raw
cracker barrel, chicken tenderloin platter, fried
cracker barrel, chicken tenderloin platter, fried, from kid's menu
cracker barrel, coleslaw
cracker barrel, country fried shrimp platter
cracker barrel, farm raised catfish platter
cracker barrel, grilled sirloin steak
cracker barrel, macaroni n' cheese
cracker barrel, macaroni n' cheese plate, from kid's menu
cracker barrel, onion rings, thick-cut
cracker barrel, steak fries
cracker meal
crackers, cheese, low sodium
crackers, cheese, reduced fat
crackers, cheese, regular
crackers, cheese, sandwich-type with cheese filling
crackers, cheese, sandwich-type with peanut butter filling
crackers, cheese, whole grain
crackers, cream, gamesa sabrosas
crackers, cream, la moderna rikis cream crackers
crackers, crispbread, rye
crackers, flavored, fish-shaped
crackers, gluten-free, multi-seeded and multigrain
crackers, gluten-free, multigrain and vegetable, made with corn starch and white rice flour
crackers, matzo, egg
crackers, matzo, egg and onion
crackers, matzo, plain
crackers, matzo, whole-wheat
crackers, melba toast, plain
crackers, melba toast, plain, without salt
crackers, melba toast, rye (includes pumpernickel)
crackers, melba toast, wheat
crackers, milk
crackers, multigrain
crackers, rusk toast
crackers, rye, sandwich-type with cheese filling
crackers, rye, wafers, plain
crackers, rye, wafers, seasoned
crackers, saltines (includes oyster, soda, soup)
crackers, saltines, fat-free, low-sodium
crackers, saltines, low salt (includes oyster, soda, soup)
crackers, saltines, unsalted tops (includes oyster, soda, soup)
crackers, saltines, whole wheat (includes multi-grain)
crackers, sandwich-type, peanut butter filled, reduced fat
crackers, snack, goya crackers
crackers, standard snack-type, regular
crackers, standard snack-type, regular, low salt
crackers, standard snack-type, sandwich, with cheese filling
crackers, standard snack-type, sandwich, with peanut butter filling
crackers, standard snack-type, with whole wheat
crackers, toast thins, low sodium
crackers, water biscuits
crackers, wheat, low salt
crackers, wheat, reduced fat
crackers, wheat, regular
crackers, wheat, sandwich, with cheese filling
crackers, wheat, sandwich, with peanut butter filling
crackers, whole grain, sandwich-type, with peanut butter filling
crackers, whole-wheat
crackers, whole-wheat, low salt
crackers, whole-wheat, reduced fat
cranberries, dried, sweetened
cranberries, raw
cranberries, wild, bush, raw (alaska native)
cranberry juice blend, 100% juice, bottled, with added vitamin c and calcium
cranberry juice cocktail, bottled
cranberry juice cocktail, bottled, low calorie, with calcium, saccharin and corn sweetener
cranberry juice cocktail, frozen concentrate
cranberry juice cocktail, frozen concentrate, prepared with water
cranberry juice, unsweetened
cranberry sauce, canned, sweetened
cranberry sauce, jellied, canned, ocean spray
cranberry sauce, whole, canned, ocean spray
cranberry, low bush or lingenberry, raw (alaska native)
cranberry-orange relish, canned
cream puff shell, prepared from recipe
cream puff, eclair, custard or cream filled, iced
cream substitute, flavored, liquid
cream substitute, flavored, powdered
cream substitute, liquid, light
cream substitute, liquid, with hydrogenated vegetable oil and soy protein
cream substitute, liquid, with lauric acid oil and sodium caseinate
cream substitute, powdered
cream substitute, powdered, light
cream, fluid, half and half
cream, fluid, heavy whipping
cream, fluid, light (coffee cream or table cream)
cream, fluid, light whipping
cream, half and half, fat free
cream, half and half, lowfat
cream, sour, cultured
cream, sour, reduced fat, cultured
cream, whipped, cream topping, pressurized
creamy dressing, made with sour cream and/or buttermilk and oil, reduced calorie
creamy dressing, made with sour cream and/or buttermilk and oil, reduced calorie, cholesterol-free
creamy dressing, made with sour cream and/or buttermilk and oil, reduced calorie, fat-free
cress, garden, cooked, boiled, drained, with salt
cress, garden, cooked, boiled, drained, without salt
cress, garden, raw
croissants, apple
croissants, butter
croissants, cheese
croutons, plain
croutons, seasoned
crunchmaster, multi-grain crisps, snack crackers, gluten-free
crustaceans, crab, alaska king, cooked, moist heat
crustaceans, crab, alaska king, imitation, made from surimi
crustaceans, crab, alaska king, raw
crustaceans, crab, blue, canned
crustaceans, crab, blue, cooked, moist heat
crustaceans, crab, blue, crab cakes, home recipe
crustaceans, crab, blue, raw
crustaceans, crab, dungeness, cooked, moist heat
crustaceans, crab, dungeness, raw
crustaceans, crab, queen, cooked, moist heat
crustaceans, crab, queen, raw
crustaceans, crayfish, mixed species, farmed, cooked, moist heat
crustaceans, crayfish, mixed species, farmed, raw
crustaceans, crayfish, mixed species, wild, cooked, moist heat
crustaceans, crayfish, mixed species, wild, raw
crustaceans, lobster, northern, cooked, moist heat
crustaceans, lobster, northern, raw
crustaceans, shrimp, cooked (not previously frozen)
crustaceans, shrimp, mixed species, canned
crustaceans, shrimp, mixed species, cooked, breaded and fried
crustaceans, shrimp, mixed species, cooked, moist heat (may have been previously frozen)
crustaceans, shrimp, mixed species, imitation, made from surimi
crustaceans, shrimp, mixed species, raw (may have been previously frozen)
crustaceans, shrimp, raw (not previously frozen)
crustaceans, spiny lobster, mixed species, cooked, moist heat
crustaceans, spiny lobster, mixed species, raw
cucumber, peeled, raw
cucumber, with peel, raw
currants, european black, raw
currants, red and white, raw
currants, zante, dried
custard-apple, (bullock's-heart), raw
dandelion greens, cooked, boiled, drained, with salt
dandelion greens, cooked, boiled, drained, without salt
dandelion greens, raw
danish pastry, cheese
danish pastry, cinnamon, enriched
danish pastry, cinnamon, unenriched
danish pastry, fruit, enriched (includes apple, cinnamon, raisin, lemon, raspberry, strawberry)
danish pastry, fruit, unenriched (includes apple, cinnamon, raisin, strawberry)
danish pastry, lemon, unenriched
danish pastry, nut (includes almond, raisin nut, cinnamon nut)
danish pastry, raspberry, unenriched
dates, deglet noor
dates, medjool
deer (venison), sitka, raw (alaska native)
denny's, chicken nuggets, star shaped, from kid's menu
denny's, chicken strips
denny's, coleslaw
denny's, fish fillet, battered or breaded, fried
denny's, french fries
denny's, golden fried shrimp
denny's, hash browns
denny's, macaroni & cheese, from kid's menu
denny's, mozzarella cheese sticks
denny's, onion rings
denny's, spaghetti and meatballs
denny's, top sirloin steak
dessert topping, powdered
dessert topping, powdered, 1.5 ounce prepared with 1/2 cup milk
dessert topping, pressurized
dessert topping, semi solid, frozen
desserts, apple crisp, prepared-from-recipe
desserts, egg custard, baked, prepared-from-recipe
desserts, flan, caramel custard, prepared-from-recipe
desserts, mousse, chocolate, prepared-from-recipe
desserts, rennin, chocolate, dry mix
desserts, rennin, tablets, unsweetened
desserts, rennin, vanilla, dry mix
digiorno pizza, cheese topping, cheese stuffed crust, frozen, baked
digiorno pizza, cheese topping, rising crust, frozen, baked
digiorno pizza, cheese topping, thin crispy crust, frozen, baked
digiorno pizza, pepperoni topping, cheese stuffed crust, frozen, baked
digiorno pizza, pepperoni topping, rising crust, frozen, baked
digiorno pizza, pepperoni topping, thin crispy crust, frozen, baked
digiorno pizza, supreme topping, rising crust, frozen, baked
digiorno pizza, supreme topping, thin crispy crust, frozen, baked
dill weed, fresh
dip, bean, original flavor
dip, frito's, bean, original flavor
dip, old el paso, cheese 'n salsa, medium
dip, salsa con queso, cheese and salsa- medium
dip, tostitos, salsa con queso, medium
dock, cooked, boiled, drained, with salt
dock, cooked, boiled, drained, without salt
dock, raw
domino's 14" cheese pizza, classic hand-tossed crust
domino's 14" cheese pizza, crunchy thin crust
domino's 14" cheese pizza, ultimate deep dish crust
domino's 14" extravaganzza feast pizza, classic hand-tossed crust
domino's 14" pepperoni pizza, classic hand-tossed crust
domino's 14" pepperoni pizza, crunchy thin crust
domino's 14" pepperoni pizza, ultimate deep dish crust
domino's 14" sausage pizza, classic hand-tossed crust
domino's 14" sausage pizza, crunchy thin crust
domino's 14" sausage pizza, ultimate deep dish crust
doughnuts, cake-type, chocolate, sugared or glazed
doughnuts, cake-type, plain (includes unsugared, old-fashioned)
doughnuts, cake-type, plain, chocolate-coated or frosted
doughnuts, cake-type, plain, sugared or glazed
doughnuts, french crullers, glazed
doughnuts, yeast-leavened, glazed, enriched (includes honey buns)
doughnuts, yeast-leavened, glazed, unenriched (includes honey buns)
doughnuts, yeast-leavened, with creme filling
doughnuts, yeast-leavened, with jelly filling
dove, cooked (includes squab)
dressing, honey mustard, fat-free
drumstick leaves, cooked, boiled, drained, with salt
drumstick leaves, cooked, boiled, drained, without salt
drumstick leaves, raw
drumstick pods, cooked, boiled, drained, with salt
drumstick pods, cooked, boiled, drained, without salt
drumstick pods, raw
duck, domesticated, liver, raw
duck, domesticated, meat and skin, cooked, roasted
duck, domesticated, meat and skin, raw
duck, domesticated, meat only, cooked, roasted
duck, domesticated, meat only, raw
duck, scoter, white-winged, meat (alaska native)
duck, wild, breast, meat only, raw
duck, wild, meat and skin, raw
duck, young duckling, domesticated, white pekin, breast, meat and skin, boneless, cooked, roasted
duck, young duckling, domesticated, white pekin, breast, meat only, boneless, cooked without skin, broiled
duck, young duckling, domesticated, white pekin, leg, meat and skin, bone in, cooked, roasted
duck, young duckling, domesticated, white pekin, leg, meat only, bone in, cooked without skin, braised
dulce de leche
dumpling, potato- or cheese-filled, frozen
durian, raw or frozen
dutch brand loaf, chicken, pork and beef
edamame, frozen, prepared
edamame, frozen, unprepared
egg custards, dry mix
egg custards, dry mix, prepared with 2% milk
egg custards, dry mix, prepared with whole milk
egg mix, usda commodity
egg rolls, chicken, refrigerated, heated
egg rolls, pork, refrigerated, heated
egg rolls, vegetable, frozen, prepared
egg substitute, liquid or frozen, fat free
egg substitute, powder
egg, duck, whole, fresh, raw
egg, goose, whole, fresh, raw
egg, quail, whole, fresh, raw
egg, turkey, whole, fresh, raw
egg, white, dried
egg, white, dried, flakes, stabilized, glucose reduced
egg, white, dried, powder, stabilized, glucose reduced
egg, white, dried, stabilized, glucose reduced
egg, white, raw, fresh
egg, white, raw, frozen, pasteurized
egg, whole, cooked, fried
egg, whole, cooked, hard-boiled
egg, whole, cooked, omelet
egg, whole, cooked, poached
egg, whole, cooked, scrambled
egg, whole, dried
egg, whole, dried, stabilized, glucose reduced
egg, whole, raw, fresh
egg, whole, raw, frozen, pasteurized
egg, whole, raw, frozen, salted, pasteurized
egg, yolk, dried
egg, yolk, raw, fresh
egg, yolk, raw, frozen, pasteurized
egg, yolk, raw, frozen, salted, pasteurized
egg, yolk, raw, frozen, sugared, pasteurized
eggnog
eggplant, cooked, boiled, drained, with salt
eggplant, cooked, boiled, drained, without salt
eggplant, pickled
eggplant, raw
eggs, scrambled, frozen mixture
elderberries, raw
elk, free range, ground, cooked patties (shoshone bannock)
elk, free range, ground, raw (shoshone bannock)
elk, free range, roast, eye of round, cooked (shoshone bannock)
elk, free range, roast, eye of round, raw (shoshone bannock)
emu, fan fillet, cooked, broiled
emu, fan fillet, raw
emu, flat fillet, raw
emu, full rump, cooked, broiled
emu, full rump, raw
emu, ground, cooked, pan-broiled
emu, ground, raw
emu, inside drum, raw
emu, inside drums, cooked, broiled
emu, outside drum, raw
emu, oyster, raw
emu, top loin, cooked, broiled
endive, raw
english muffins, mixed-grain (includes granola)
english muffins, mixed-grain, toasted (includes granola)
english muffins, plain, enriched, with ca prop (includes sourdough)
english muffins, plain, enriched, without calcium propionate(includes sourdough)
english muffins, plain, toasted, enriched, with calcium propionate (includes sourdough)
english muffins, plain, unenriched, with calcium propionate (includes sourdough)
english muffins, plain, unenriched, without calcium propionate (includes sourdough)
english muffins, raisin-cinnamon (includes apple-cinnamon)
english muffins, raisin-cinnamon, toasted (includes apple-cinnamon)
english muffins, wheat
english muffins, wheat, toasted
english muffins, whole grain white
english muffins, whole-wheat
english muffins, whole-wheat, toasted
epazote, raw
eppaw, raw
escarole, cooked, boiled, drained, no salt added
falafel, home-prepared
famous amos, chocolate chip cookies
famous amos, chocolate chip pecan cookies
famous amos, chocolate sandwich creme cookies
famous amos, vanilla sandwich creme cookies
fast food, biscuit
fast food, pizza chain, 14" pizza, cheese topping, regular crust
fast food, pizza chain, 14" pizza, cheese topping, stuffed crust
fast food, pizza chain, 14" pizza, cheese topping, thick crust
fast food, pizza chain, 14" pizza, cheese topping, thin crust
fast food, pizza chain, 14" pizza, meat and vegetable topping, regular crust
fast food, pizza chain, 14" pizza, pepperoni topping, regular crust
fast food, pizza chain, 14" pizza, pepperoni topping, thick crust
fast food, pizza chain, 14" pizza, pepperoni topping, thin crust
fast food, pizza chain, 14" pizza, sausage topping, regular crust
fast food, pizza chain, 14" pizza, sausage topping, thick crust
fast food, pizza chain, 14" pizza, sausage topping, thin crust
fast foods, bagel, with breakfast steak, egg, cheese, and condiments
fast foods, bagel, with egg, sausage patty, cheese, and condiments
fast foods, biscuit with egg and steak
fast foods, biscuit, with crispy chicken fillet
fast foods, biscuit, with egg
fast foods, biscuit, with egg and bacon
fast foods, biscuit, with egg and ham
fast foods, biscuit, with egg and sausage
fast foods, biscuit, with egg, cheese, and bacon
fast foods, biscuit, with ham
fast foods, biscuit, with sausage
fast foods, breadstick, soft, prepared with garlic and parmesan cheese
fast foods, breakfast burrito, with egg, cheese, and sausage
fast foods, burrito, with beans
fast foods, burrito, with beans and beef
fast foods, burrito, with beans and cheese
fast foods, burrito, with beans, cheese, and beef
fast foods, cheeseburger, double, regular patty and bun, with condiments
fast foods, cheeseburger; double, large patty, with condiments and vegetables
fast foods, cheeseburger; double, large patty; with condiments
fast foods, cheeseburger; double, large patty; with condiments, vegetables and mayonnaise
fast foods, cheeseburger; double, regular patty, with condiments and vegetables
fast foods, cheeseburger; double, regular patty; double decker bun with condiments and special sauce
fast foods, cheeseburger; double, regular patty; plain
fast foods, cheeseburger; double, regular patty; with condiments
fast foods, cheeseburger; double, regular, patty and bun; with condiments and vegetables
fast foods, cheeseburger; single, large patty; plain
fast foods, cheeseburger; single, large patty; with condiments
fast foods, cheeseburger; single, large patty; with condiments and bacon
fast foods, cheeseburger; single, large patty; with condiments and vegetables
fast foods, cheeseburger; single, large patty; with condiments, vegetables and ham
fast foods, cheeseburger; single, large patty; with condiments, vegetables and mayonnaise
fast foods, cheeseburger; single, regular patty, with condiments
fast foods, cheeseburger; single, regular patty, with condiments and vegetables
fast foods, cheeseburger; single, regular patty; plain
fast foods, cheeseburger; triple, regular patty; plain
fast foods, chicken fillet sandwich, plain with pickles
fast foods, chicken tenders
fast foods, chicken, breaded and fried, boneless pieces, plain
fast foods, coleslaw
fast foods, crispy chicken filet sandwich, with lettuce and mayonnaise
fast foods, crispy chicken in tortilla, with lettuce, cheese, and ranch sauce
fast foods, crispy chicken, bacon, and tomato club sandwich, with cheese, lettuce, and mayonnaise
fast foods, croissant, with egg and cheese
fast foods, croissant, with egg, cheese, and bacon
fast foods, croissant, with egg, cheese, and ham
fast foods, croissant, with egg, cheese, and sausage
fast foods, egg, scrambled
fast foods, english muffin, with cheese and sausage
fast foods, english muffin, with egg, cheese, and canadian bacon
fast foods, english muffin, with egg, cheese, and sausage
fast foods, fish sandwich, with tartar sauce
fast foods, fish sandwich, with tartar sauce and cheese
fast foods, french toast sticks
fast foods, french toast with butter
fast foods, fried chicken, breast, meat and skin and breading
fast foods, fried chicken, breast, meat only, skin and breading removed
fast foods, fried chicken, drumstick, meat and skin with breading
fast foods, fried chicken, drumstick, meat only, skin and breading removed
fast foods, fried chicken, skin and breading from all pieces
fast foods, fried chicken, thigh, meat and skin and breading
fast foods, fried chicken, thigh, meat only, skin and breading removed
fast foods, fried chicken, wing, meat and skin and breading
fast foods, fried chicken, wing, meat only, skin and breading removed
fast foods, griddle cake sandwich, egg, cheese, and bacon
fast foods, griddle cake sandwich, egg, cheese, and sausage
fast foods, griddle cake sandwich, sausage
fast foods, grilled chicken filet sandwich, with lettuce, tomato and spread
fast foods, grilled chicken in tortilla, with lettuce, cheese, and ranch sauce
fast foods, grilled chicken, bacon and tomato club sandwich, with cheese, lettuce, and mayonnaise
fast foods, hamburger, large, single patty, with condiments
fast foods, hamburger, large, triple patty, with condiments
fast foods, hamburger; double, large patty; with condiments and vegetables
fast foods, hamburger; double, large patty; with condiments, vegetables and mayonnaise
fast foods, hamburger; double, regular patty; with condiments
fast foods, hamburger; double, regular, patty; plain
fast foods, hamburger; single, large patty; plain
fast foods, hamburger; single, large patty; with condiments and vegetables
fast foods, hamburger; single, large patty; with condiments, vegetables and mayonnaise
fast foods, hamburger; single, regular patty; double decker bun with condiments and special sauce
fast foods, hamburger; single, regular patty; plain
fast foods, hamburger; single, regular patty; with condiments
fast foods, hamburger; single, regular patty; with condiments and vegetables
fast foods, hotdog, plain
fast foods, hotdog, with chili
fast foods, hotdog, with corn flour coating (corndog)
fast foods, hush puppies
fast foods, miniature cinnamon rolls
fast foods, nachos, with cheese
fast foods, nachos, with cheese, beans, ground beef, and tomatoes
fast foods, onion rings, breaded and fried
fast foods, potato, french fried in vegetable oil
fast foods, potato, mashed
fast foods, potatoes, hash browns, round pieces or patty
fast foods, quesadilla, with chicken
fast foods, roast beef sandwich, plain
fast foods, shrimp, breaded and fried
fast foods, strawberry banana smoothie made with ice and low-fat yogurt
fast foods, submarine sandwich, bacon, lettuce, and tomato on white bread
fast foods, submarine sandwich, cold cut on white bread with lettuce and tomato
fast foods, submarine sandwich, ham on white bread with lettuce and tomato
fast foods, submarine sandwich, meatball marinara on white bread
fast foods, submarine sandwich, oven roasted chicken on white bread with lettuce and tomato
fast foods, submarine sandwich, roast beef on white bread with lettuce and tomato
fast foods, submarine sandwich, steak and cheese on white bread with cheese, lettuce and tomato
fast foods, submarine sandwich, sweet onion chicken teriyaki on white bread with lettuce, tomato and sweet onion sauce
fast foods, submarine sandwich, tuna on white bread with lettuce and tomato
fast foods, submarine sandwich, turkey breast on white bread with lettuce and tomato
fast foods, submarine sandwich, turkey, roast beef and ham on white bread with lettuce and tomato
fast foods, sundae, caramel
fast foods, sundae, hot fudge
fast foods, sundae, strawberry
fast foods, taco salad
fast foods, taco with beef, cheese and lettuce, hard shell
fast foods, taco with beef, cheese and lettuce, soft
fast foods, taco with chicken, lettuce and cheese, soft
fast foods, vanilla, light, soft-serve ice cream, with cone
fat free ice cream, no sugar added, flavors other than chocolate
fat, beef tallow
fat, chicken
fat, duck
fat, goose
fat, mutton tallow
fat, turkey
feijoa, raw
fennel, bulb, raw
fiddlehead ferns, frozen, unprepared
fiddlehead ferns, raw
figs, canned, extra heavy syrup pack, solids and liquids
figs, canned, heavy syrup pack, solids and liquids
figs, canned, light syrup pack, solids and liquids
figs, canned, water pack, solids and liquids
figs, dried, stewed
figs, dried, uncooked
figs, raw
finger snacks, gerber graduate puffs, apple and cinnamon
fireweed, leaves, raw
fireweed, young leaves, raw (alaska native)
fish broth
fish oil, cod liver
fish oil, herring
fish oil, menhaden
fish oil, menhaden, fully hydrogenated
fish oil, salmon
fish oil, sardine
fish, anchovy, european, canned in oil, drained solids
fish, anchovy, european, raw
fish, bass, fresh water, mixed species, raw
fish, bass, freshwater, mixed species, cooked, dry heat
fish, bass, striped, cooked, dry heat
fish, bass, striped, raw
fish, blackfish, whole (alaska native)
fish, bluefish, cooked, dry heat
fish, bluefish, raw
fish, burbot, cooked, dry heat
fish, burbot, raw
fish, butterfish, cooked, dry heat
fish, butterfish, raw
fish, carp, cooked, dry heat
fish, carp, raw
fish, catfish, channel, cooked, breaded and fried
fish, catfish, channel, farmed, cooked, dry heat
fish, catfish, channel, farmed, raw
fish, catfish, channel, wild, cooked, dry heat
fish, catfish, channel, wild, raw
fish, caviar, black and red, granular
fish, cisco, raw
fish, cisco, smoked
fish, cod, atlantic, canned, solids and liquid
fish, cod, atlantic, cooked, dry heat
fish, cod, atlantic, dried and salted
fish, cod, atlantic, raw
fish, cod, pacific, cooked (not previously frozen)
fish, cod, pacific, cooked, dry heat (may have been previously frozen)
fish, cod, pacific, raw (may have been previously frozen)
fish, cod, pacific, raw (not previously frozen)
fish, croaker, atlantic, cooked, breaded and fried
fish, croaker, atlantic, raw
fish, cusk, cooked, dry heat
fish, cusk, raw
fish, devilfish, meat (alaska native)
fish, drum, freshwater, cooked, dry heat
fish, drum, freshwater, raw
fish, eel, mixed species, cooked, dry heat
fish, eel, mixed species, raw
fish, fish sticks, frozen, prepared
fish, flatfish (flounder and sole species), cooked, dry heat
fish, flatfish (flounder and sole species), raw
fish, gefiltefish, commercial, sweet recipe
fish, grouper, mixed species, cooked, dry heat
fish, grouper, mixed species, raw
fish, haddock, cooked, dry heat
fish, haddock, raw
fish, haddock, smoked
fish, halibut, atlantic and pacific, cooked, dry heat
fish, halibut, atlantic and pacific, raw
fish, halibut, cooked, with skin (alaska native)
fish, halibut, greenland, cooked, dry heat
fish, halibut, greenland, raw
fish, halibut, raw, with skin (alaska native)
fish, herring eggs on giant kelp, pacific (alaska native)
fish, herring eggs, pacific, dry (alaska native)
fish, herring eggs, pacific, plain (alaska native)
fish, herring, atlantic, cooked, dry heat
fish, herring, atlantic, kippered
fish, herring, atlantic, pickled
fish, herring, atlantic, raw
fish, herring, pacific, cooked, dry heat
fish, herring, pacific, flesh, air-dried, packed in oil (alaska native)
fish, herring, pacific, raw
fish, ling, cooked, dry heat
fish, ling, raw
fish, lingcod, cooked, dry heat
fish, lingcod, liver (alaska native)
fish, lingcod, meat, raw (alaska native)
fish, lingcod, raw
fish, mackerel, atlantic, cooked, dry heat
fish, mackerel, atlantic, raw
fish, mackerel, jack, canned, drained solids
fish, mackerel, king, cooked, dry heat
fish, mackerel, king, raw
fish, mackerel, pacific and jack, mixed species, cooked, dry heat
fish, mackerel, pacific and jack, mixed species, raw
fish, mackerel, salted
fish, mackerel, spanish, cooked, dry heat
fish, mackerel, spanish, raw
fish, mahimahi, cooked, dry heat
fish, mahimahi, raw
fish, milkfish, cooked, dry heat
fish, milkfish, raw
fish, monkfish, cooked, dry heat
fish, monkfish, raw
fish, mullet, striped, cooked, dry heat
fish, mullet, striped, raw
fish, ocean perch, atlantic, cooked, dry heat
fish, ocean perch, atlantic, raw
fish, perch, mixed species, cooked, dry heat
fish, perch, mixed species, raw
fish, pike, northern, cooked, dry heat
fish, pike, northern, liver (alaska native)
fish, pike, northern, raw
fish, pike, walleye, cooked, dry heat
fish, pike, walleye, raw
fish, pollock, alaska, cooked (not previously frozen)
fish, pollock, alaska, cooked, dry heat (may have been previously frozen)
fish, pollock, alaska, raw (may have been previously frozen)
fish, pollock, alaska, raw (not previously frozen)
fish, pollock, atlantic, cooked, dry heat
fish, pollock, atlantic, raw
fish, pompano, florida, cooked, dry heat
fish, pompano, florida, raw
fish, pout, ocean, cooked, dry heat
fish, pout, ocean, raw
fish, rockfish, pacific, mixed species, cooked, dry heat
fish, rockfish, pacific, mixed species, raw
fish, roe, mixed species, cooked, dry heat
fish, roe, mixed species, raw
fish, roughy, orange, cooked, dry heat
fish, roughy, orange, raw
fish, sablefish, cooked, dry heat
fish, sablefish, raw
fish, sablefish, smoked
fish, salmon, atlantic, farmed, cooked, dry heat
fish, salmon, atlantic, farmed, raw
fish, salmon, atlantic, wild, cooked, dry heat
fish, salmon, atlantic, wild, raw
fish, salmon, chinook, cooked, dry heat
fish, salmon, chinook, raw
fish, salmon, chinook, smoked
fish, salmon, chinook, smoked, (lox), regular
fish, salmon, chum, canned, drained solids with bone
fish, salmon, chum, canned, without salt, drained solids with bone
fish, salmon, chum, cooked, dry heat
fish, salmon, chum, dried (alaska native)
fish, salmon, chum, raw
fish, salmon, chum, raw (alaska native)
fish, salmon, coho (silver), raw (alaska native)
fish, salmon, coho, farmed, cooked, dry heat
fish, salmon, coho, farmed, raw
fish, salmon, coho, wild, cooked, dry heat
fish, salmon, coho, wild, cooked, moist heat
fish, salmon, coho, wild, raw
fish, salmon, king (chinook), raw (alaska native)
fish, salmon, king, chinook, kippered, canned (alaska native)
fish, salmon, king, chinook, liver (alaska native)
fish, salmon, king, chinook, smoked and canned (alaska native)
fish, salmon, king, chinook, smoked, brined (alaska native)
fish, salmon, king, with skin, kippered, (alaska native)
fish, salmon, pink, canned, drained solids
fish, salmon, pink, canned, drained solids, without skin and bones
fish, salmon, pink, canned, total can contents
fish, salmon, pink, canned, without salt, solids with bone and liquid
fish, salmon, pink, cooked, dry heat
fish, salmon, pink, raw
fish, salmon, red, (sockeye), canned, smoked (alaska native)
fish, salmon, red, (sockeye), kippered (alaska native)
fish, salmon, red, canned, bones removed (alaska native)
fish, salmon, sockeye (red), raw (alaska native)
fish, salmon, sockeye, canned, drained solids
fish, salmon, sockeye, canned, without salt, drained solids with bone
fish, salmon, sockeye, cooked, dry heat
fish, salmon, sockeye, raw
fish, salmon, tipnuk, fermented (alaska native)
fish, sardine, atlantic, canned in oil, drained solids with bone
fish, sardine, pacific, canned in tomato sauce, drained solids with bone
fish, scup, cooked, dry heat
fish, scup, raw
fish, sea bass, mixed species, cooked, dry heat
fish, sea bass, mixed species, raw
fish, seatrout, mixed species, cooked, dry heat
fish, seatrout, mixed species, raw
fish, shad, american, cooked, dry heat
fish, shad, american, raw
fish, shark, mixed species, cooked, batter-dipped and fried
fish, shark, mixed species, raw
fish, sheefish, raw (alaska native)
fish, sheepshead, cooked, dry heat
fish, sheepshead, raw
fish, smelt, rainbow, cooked, dry heat
fish, smelt, rainbow, raw
fish, snapper, mixed species, cooked, dry heat
fish, snapper, mixed species, raw
fish, spot, cooked, dry heat
fish, spot, raw
fish, sturgeon, mixed species, cooked, dry heat
fish, sturgeon, mixed species, raw
fish, sturgeon, mixed species, smoked
fish, sucker, white, cooked, dry heat
fish, sucker, white, raw
fish, sunfish, pumpkin seed, cooked, dry heat
fish, sunfish, pumpkin seed, raw
fish, surimi
fish, swordfish, cooked, dry heat
fish, swordfish, raw
fish, tilapia, cooked, dry heat
fish, tilapia, raw
fish, tilefish, cooked, dry heat
fish, tilefish, raw
fish, trout, brook, raw, new york state
fish, trout, mixed species, cooked, dry heat
fish, trout, mixed species, raw
fish, trout, rainbow, farmed, cooked, dry heat
fish, trout, rainbow, farmed, raw
fish, trout, rainbow, wild, cooked, dry heat
fish, trout, rainbow, wild, raw
fish, tuna salad
fish, tuna, fresh, bluefin, cooked, dry heat
fish, tuna, fresh, bluefin, raw
fish, tuna, fresh, skipjack, raw
fish, tuna, fresh, yellowfin, raw
fish, tuna, light, canned in oil, drained solids
fish, tuna, light, canned in oil, without salt, drained solids
fish, tuna, light, canned in water, drained solids
fish, tuna, light, canned in water, without salt, drained solids
fish, tuna, skipjack, fresh, cooked, dry heat
fish, tuna, white, canned in oil, drained solids
fish, tuna, white, canned in oil, without salt, drained solids
fish, tuna, white, canned in water, drained solids
fish, tuna, white, canned in water, without salt, drained solids
fish, tuna, yellowfin, fresh, cooked, dry heat
fish, turbot, european, cooked, dry heat
fish, turbot, european, raw
fish, whitefish, broad, head, eyes, cheeks and soft bones (alaska native)
fish, whitefish, broad, liver (alaska native)
fish, whitefish, dried (alaska native)
fish, whitefish, eggs (alaska native)
fish, whitefish, mixed species, cooked, dry heat
fish, whitefish, mixed species, raw
fish, whitefish, mixed species, raw (alaska native)
fish, whitefish, mixed species, smoked
fish, whiting, mixed species, cooked, dry heat
fish, whiting, mixed species, raw
fish, wolffish, atlantic, cooked, dry heat
fish, wolffish, atlantic, raw
fish, yellowtail, mixed species, cooked, dry heat
fish, yellowtail, mixed species, raw
flan, caramel custard, dry mix
flan, caramel custard, dry mix, prepared with 2% milk
flan, caramel custard, dry mix, prepared with whole milk
fluid replacement, electrolyte solution (include pedialyte)
focaccia, italian flatbread, plain
formulated bar, high fiber, chewy, oats and chocolate
formulated bar, luna bar, nutz over chocolate
formulated bar, mars snackfood us, cocoavia, chocolate almond snack bar
formulated bar, mars snackfood us, cocoavia, chocolate blueberry snack bar
formulated bar, mars snackfood us, snickers marathon chewy chocolate peanut bar
formulated bar, mars snackfood us, snickers marathon double chocolate nut bar
formulated bar, mars snackfood us, snickers marathon energy bar, all flavors
formulated bar, mars snackfood us, snickers marathon honey nut oat bar
formulated bar, mars snackfood us, snickers marathon multigrain crunch bar
formulated bar, mars snackfood us, snickers marathon protein performance bar, caramel nut rush
formulated bar, power bar, chocolate
formulated bar, slim-fast optima meal bar, milk chocolate peanut
formulated bar, south beach protein bar
formulated bar, zone perfect classic crunch bar, mixed flavors
frankfurter, beef, heated
frankfurter, beef, low fat
frankfurter, beef, pork, and turkey, fat free
frankfurter, beef, unheated
frankfurter, chicken
frankfurter, low sodium
frankfurter, meat
frankfurter, meat and poultry, cooked, boiled
frankfurter, meat and poultry, cooked, grilled
frankfurter, meat and poultry, low fat
frankfurter, meat and poultry, unheated
frankfurter, meat, heated
frankfurter, meatless
frankfurter, pork
frankfurter, turkey
french toast, frozen, ready-to-heat
french toast, prepared from recipe, made with low fat (2%) milk
frijoles rojos volteados (refried beans, red, canned)
frog legs, raw
frostings, chocolate, creamy, dry mix
frostings, chocolate, creamy, dry mix, prepared with butter
frostings, chocolate, creamy, dry mix, prepared with margarine
frostings, chocolate, creamy, ready-to-eat
frostings, coconut-nut, ready-to-eat
frostings, cream cheese-flavor, ready-to-eat
frostings, glaze, chocolate, prepared-from-recipe, with butter, nfsmi recipe no. c-32
frostings, glaze, prepared-from-recipe
frostings, vanilla, creamy, dry mix
frostings, vanilla, creamy, dry mix, prepared with margarine
frostings, vanilla, creamy, ready-to-eat
frostings, white, fluffy, dry mix
frostings, white, fluffy, dry mix, prepared with water
frozen novelties, fruit and juice bars
frozen novelties, ice cream type, chocolate or caramel covered, with nuts
frozen novelties, ice cream type, sundae, prepackaged
frozen novelties, ice cream type, vanilla ice cream, light, no sugar added, chocolate coated
frozen novelties, ice type, fruit, no sugar added
frozen novelties, ice type, italian, restaurant-prepared
frozen novelties, ice type, lime
frozen novelties, ice type, pineapple-coconut
frozen novelties, ice type, pop
frozen novelties, ice type, pop, with low calorie sweetener
frozen novelties, ice type, sugar free, orange, cherry, and grape popsicle pops
frozen novelties, juice type, juice with cream
frozen novelties, juice type, orange
frozen novelties, juice type, popsicle scribblers
frozen novelties, klondike, slim-a-bear chocolate cone
frozen novelties, klondike, slim-a-bear fudge bar, 98% fat free, no sugar added
frozen novelties, klondike, slim-a-bear vanilla sandwich
frozen novelties, klondike, slim-a-bear, no sugar added, stickless bar
frozen novelties, no sugar added creamsicle pops
frozen novelties, no sugar added, fudgsicle pops
frozen novelties, sugar free, creamsicle pops
frozen yogurts, chocolate
frozen yogurts, chocolate, nonfat milk, sweetened without sugar
frozen yogurts, chocolate, soft-serve
frozen yogurts, flavors other than chocolate
frozen yogurts, vanilla, soft-serve
fruit butters, apple
fruit cocktail, (peach and pineapple and pear and grape and cherry), canned, extra heavy syrup, solids and liquids
fruit cocktail, (peach and pineapple and pear and grape and cherry), canned, extra light syrup, solids and liquids
fruit cocktail, (peach and pineapple and pear and grape and cherry), canned, heavy syrup, solids and liquids
fruit cocktail, (peach and pineapple and pear and grape and cherry), canned, juice pack, solids and liquids
fruit cocktail, (peach and pineapple and pear and grape and cherry), canned, light syrup, solids and liquids
fruit cocktail, (peach and pineapple and pear and grape and cherry), canned, water pack, solids and liquids
fruit cocktail, canned, heavy syrup, drained
fruit juice smoothie, bolthouse farms, berry boost
fruit juice smoothie, bolthouse farms, green goodness
fruit juice smoothie, bolthouse farms, strawberry banana
fruit juice smoothie, naked juice, blue machine
fruit juice smoothie, naked juice, green machine
fruit juice smoothie, naked juice, mighty mango
fruit juice smoothie, naked juice, strawberry banana
fruit juice smoothie, odwalla, original superfood
fruit juice smoothie, odwalla, strawberry banana
fruit salad, (peach and pear and apricot and pineapple and cherry), canned, extra heavy syrup, solids and liquids
fruit salad, (peach and pear and apricot and pineapple and cherry), canned, heavy syrup, solids and liquids
fruit salad, (peach and pear and apricot and pineapple and cherry), canned, juice pack, solids and liquids
fruit salad, (peach and pear and apricot and pineapple and cherry), canned, light syrup, solids and liquids
fruit salad, (peach and pear and apricot and pineapple and cherry), canned, water pack, solids and liquids
fruit salad, (pineapple and papaya and banana and guava), tropical, canned, heavy syrup, solids and liquids
fruit syrup
frybread, made with lard (apache)
frybread, made with lard (navajo)
fungi, cloud ears, dried
game meat , bison, ground, raw
game meat , bison, top sirloin, separable lean only, 1" steak, cooked, broiled
game meat, antelope, cooked, roasted
game meat, antelope, raw
game meat, bear, cooked, simmered
game meat, bear, raw
game meat, beaver, cooked, roasted
game meat, beaver, raw
game meat, beefalo, composite of cuts, cooked, roasted
game meat, beefalo, composite of cuts, raw
game meat, bison, chuck, shoulder clod, separable lean only, cooked, braised
game meat, bison, chuck, shoulder clod, separable lean only, raw
game meat, bison, ground, cooked, pan-broiled
game meat, bison, ribeye, separable lean only, 1" steak, cooked, broiled
game meat, bison, ribeye, separable lean only, trimmed to 0" fat, raw
game meat, bison, separable lean only, cooked, roasted
game meat, bison, separable lean only, raw
game meat, bison, shoulder clod, separable lean only, trimmed to 0" fat, raw
game meat, bison, top round, separable lean only, 1" steak, cooked, broiled
game meat, bison, top round, separable lean only, 1" steak, raw
game meat, bison, top sirloin, separable lean only, trimmed to 0" fat, raw
game meat, boar, wild, cooked, roasted
game meat, boar, wild, raw
game meat, buffalo, water, cooked, roasted
game meat, buffalo, water, raw
game meat, caribou, cooked, roasted
game meat, caribou, raw
game meat, deer, cooked, roasted
game meat, deer, ground, cooked, pan-broiled
game meat, deer, ground, raw
game meat, deer, loin, separable lean only, 1" steak, cooked, broiled
game meat, deer, raw
game meat, deer, shoulder clod, separable lean only, cooked, braised
game meat, deer, tenderloin, separable lean only, cooked, broiled
game meat, deer, top round, separable lean only, 1" steak, cooked, broiled
game meat, elk, cooked, roasted
game meat, elk, ground, cooked, pan-broiled
game meat, elk, ground, raw
game meat, elk, loin, separable lean only, cooked, broiled
game meat, elk, raw
game meat, elk, round, separable lean only, cooked, broiled
game meat, elk, tenderloin, separable lean only, cooked, broiled
game meat, goat, cooked, roasted
game meat, horse, cooked, roasted
game meat, horse, raw
game meat, moose, cooked, roasted
game meat, moose, raw
game meat, muskrat, cooked, roasted
game meat, muskrat, raw
game meat, opossum, cooked, roasted
game meat, rabbit, domesticated, composite of cuts, cooked, roasted
game meat, rabbit, domesticated, composite of cuts, cooked, stewed
game meat, rabbit, domesticated, composite of cuts, raw
game meat, rabbit, wild, cooked, stewed
game meat, rabbit, wild, raw
game meat, raccoon, cooked, roasted
game meat, squirrel, cooked, roasted
game meat, squirrel, raw
gardenburger black bean chipotle burger, frozen, unprepared
gardenburger flame grilled burger, frozen, unprepared
gardenburger original, frozen, unprepared
gardenburger savory portabella veggie burger, frozen, unprepared
gardenburger sun-dried tomato basil burger, frozen, unprepared
gardenburger veggie medley burger, frozen, unprepared
garlic bread, frozen
garlic, raw
gelatin desserts, dry mix
gelatin desserts, dry mix, prepared with water
gelatin desserts, dry mix, reduced calorie, with aspartame
gelatin desserts, dry mix, reduced calorie, with aspartame, added phosphorus, potassium, sodium, vitamin c
gelatin desserts, dry mix, reduced calorie, with aspartame, no added sodium
gelatin desserts, dry mix, reduced calorie, with aspartame, prepared with water
gelatin desserts, dry mix, with added ascorbic acid, sodium-citrate and salt
gelatins, dry powder, unsweetened
general mills, betty crocker supermoist yellow cake mix, dry
george weston bakeries, brownberry sage and onion stuffing mix, dry
george weston bakeries, thomas english muffins
ginger root, pickled, canned, with artificial sweetener
ginger root, raw
girl scouts, caramel dulce de leche cookies
girl scouts, chalet cookies
girl scouts, do-si-dos cookies
girl scouts, samoas cookies
girl scouts, tagalongs cookies
girl scouts, thank u berry munch cookies
girl scouts, thin mints cookies
girl scouts, trefoils cookies
glutino, gluten free cookies, chocolate vanilla creme
glutino, gluten free cookies, vanilla creme
glutino, gluten free wafers, lemon flavored
glutino, gluten free wafers, milk chocolate
goat, raw
goji berries, dried
goose, domesticated, meat and skin, cooked, roasted
goose, domesticated, meat and skin, raw
goose, domesticated, meat only, cooked, roasted
goose, domesticated, meat only, raw
goose, liver, raw
gooseberries, canned, light syrup pack, solids and liquids
gooseberries, raw
gourd, dishcloth (towelgourd), cooked, boiled, drained, with salt
gourd, dishcloth (towelgourd), cooked, boiled, drained, without salt
gourd, dishcloth (towelgourd), raw
gourd, white-flowered (calabash), cooked, boiled, drained, with salt
gourd, white-flowered (calabash), cooked, boiled, drained, without salt
gourd, white-flowered (calabash), raw
granola bar, soft, milk chocolate coated, peanut butter
grape juice, canned or bottled, unsweetened, with added ascorbic acid
grape juice, canned or bottled, unsweetened, with added ascorbic acid and calcium
grape juice, canned or bottled, unsweetened, without added ascorbic acid
grape leaves, canned
grape leaves, raw
grapefruit juice, pink or red, with added calcium
grapefruit juice, pink, raw
grapefruit juice, white, bottled, unsweetened, ocean spray
grapefruit juice, white, canned or bottled, unsweetened
grapefruit juice, white, canned, sweetened
grapefruit juice, white, frozen concentrate, unsweetened, diluted with 3 volume water
grapefruit juice, white, frozen concentrate, unsweetened, undiluted
grapefruit juice, white, raw
grapefruit, raw, pink and red and white, all areas
grapefruit, raw, pink and red, all areas
grapefruit, raw, pink and red, california and arizona
grapefruit, raw, pink and red, florida
grapefruit, raw, white, all areas
grapefruit, raw, white, california
grapefruit, raw, white, florida
grapefruit, sections, canned, juice pack, solids and liquids
grapefruit, sections, canned, light syrup pack, solids and liquids
grapefruit, sections, canned, water pack, solids and liquids
grapes, american type (slip skin), raw
grapes, canned, thompson seedless, heavy syrup pack, solids and liquids
grapes, canned, thompson seedless, water pack, solids and liquids
grapes, muscadine, raw
grapes, red or green (european type, such as thompson seedless), raw
gravy, au jus, canned
gravy, au jus, dry
gravy, beef, canned, ready-to-serve
gravy, brown instant, dry
gravy, brown, dry
gravy, campbell's, au jus
gravy, campbell's, beef
gravy, campbell's, beef, fat free
gravy, campbell's, beef, microwavable
gravy, campbell's, brown with onions
gravy, campbell's, chicken
gravy, campbell's, chicken, fat free
gravy, campbell's, chicken, microwavable
gravy, campbell's, country style cream
gravy, campbell's, country style sausage
gravy, campbell's, golden pork
gravy, campbell's, mushroom
gravy, campbell's, turkey
gravy, campbell's, turkey, fat free
gravy, campbell's, turkey, microwavable
gravy, chicken, canned or bottled, ready-to-serve
gravy, chicken, dry
gravy, franco-american, beef, slow roast
gravy, franco-american, beef, slow roast, fat free
gravy, franco-american, chicken, slow roast
gravy, franco-american, chicken, slow roast, fat free
gravy, franco-american, turkey, slow roast
gravy, heinz home style, classic chicken
gravy, heinz home style, savory beef
gravy, instant beef, dry
gravy, instant turkey, dry
gravy, meat or poultry, low sodium, prepared
gravy, mushroom, canned
gravy, mushroom, dry, powder
gravy, onion, dry, mix
gravy, pork, dry, powder
gravy, turkey, canned, ready-to-serve
gravy, turkey, dry
gravy, unspecified type, dry
ground turkey, 85% lean, 15% fat, pan-broiled crumbles
ground turkey, 85% lean, 15% fat, patties, broiled
ground turkey, 85% lean, 15% fat, raw
ground turkey, 93% lean, 7% fat, pan-broiled crumbles
ground turkey, 93% lean, 7% fat, patties, broiled
ground turkey, 93% lean, 7% fat, raw
ground turkey, cooked
ground turkey, fat free, pan-broiled crumbles
ground turkey, fat free, patties, broiled
ground turkey, fat free, raw
ground turkey, raw
groundcherries, (cape-gooseberries or poha), raw
guanabana nectar, canned
guava nectar, canned, with added ascorbic acid
guava nectar, with sucralose, canned
guava sauce, cooked
guavas, common, raw
guavas, strawberry, raw
guinea hen, meat and skin, raw
guinea hen, meat only, raw
gums, seed gums (includes locust bean, guar)
ham and cheese loaf or roll
ham and cheese spread
ham salad spread
ham, chopped, canned
ham, chopped, not canned
ham, honey, smoked, cooked
ham, minced
ham, sliced, packaged (96% fat free, water added)
ham, sliced, regular (approximately 11% fat)
ham, smoked, extra lean, low sodium
hazelnuts, beaked (northern plains indians)
headcheese, pork
healthy request tomato juice
healthy request, cream of celery soup, condensed
healthy request, minestrone soup, condensed
healthy request, tomato soup, condensed
healthy request, vegetable soup, condensed
hearts of palm, canned
hearts of palm, raw
heinz, weight watcher, chocolate eclair, frozen
hominy, canned, white
hominy, canned, yellow
honey
honey roll sausage, beef
hormel always tender, boneless pork loin, fresh pork
hormel always tender, center cut chops, fresh pork
hormel always tender, pork loin filets, lemon garlic-flavored
hormel always tender, pork tenderloin, peppercorn-flavored
hormel always tender, pork tenderloin, teriyaki-flavored
hormel canadian style bacon
hormel pillow pak sliced turkey pepperoni
hormel, cure 81 ham
horned melon (kiwano)
horseradish, prepared
hot pockets ham 'n cheese stuffed sandwich, frozen
hot pockets, croissant pockets chicken, broccoli, and cheddar stuffed sandwich, frozen
hot pockets, meatballs & mozzarella stuffed sandwich, frozen
house foods premium firm tofu
house foods premium soft tofu
huckleberries, raw (alaska native)
hummus, commercial
hummus, home prepared
hungry man, salisbury steak with gravy, frozen, unprepared
hush puppies, prepared from recipe
hyacinth beans, mature seeds, cooked, boiled, with salt
hyacinth beans, mature seeds, cooked, boiled, without salt
hyacinth beans, mature seeds, raw
hyacinth-beans, immature seeds, cooked, boiled, drained, with salt
hyacinth-beans, immature seeds, cooked, boiled, drained, without salt
hyacinth-beans, immature seeds, raw
ice cream bar, covered with chocolate and nuts
ice cream bar, stick or nugget, with crunch coating
ice cream cone, chocolate covered, with nuts, flavors other than chocolate
ice cream cones, cake or wafer-type
ice cream cones, sugar, rolled-type
ice cream cookie sandwich
ice cream sandwich
ice cream sandwich, made with light ice cream, vanilla
ice cream sandwich, vanilla, light, no sugar added
ice cream sundae cone
ice cream, bar or stick, chocolate covered
ice cream, light, soft serve, chocolate
ice cream, lowfat, no sugar added, cone, added peanuts and chocolate sauce
ice cream, soft serve, chocolate
ice creams, breyers, 98% fat free chocolate
ice creams, breyers, 98% fat free vanilla
ice creams, breyers, all natural light french chocolate
ice creams, breyers, all natural light french vanilla
ice creams, breyers, all natural light mint chocolate chip
ice creams, breyers, all natural light vanilla
ice creams, breyers, all natural light vanilla chocolate strawberry
ice creams, breyers, no sugar added, butter pecan
ice creams, breyers, no sugar added, chocolate caramel
ice creams, breyers, no sugar added, french vanilla
ice creams, breyers, no sugar added, vanilla
ice creams, breyers, no sugar added, vanilla chocolate strawberry
ice creams, breyers, no sugar added, vanilla fudge twirl
ice creams, chocolate
ice creams, chocolate, light
ice creams, chocolate, light, no sugar added
ice creams, chocolate, rich
ice creams, french vanilla, soft-serve
ice creams, regular, low carbohydrate, chocolate
ice creams, regular, low carbohydrate, vanilla
ice creams, strawberry
ice creams, vanilla
ice creams, vanilla, fat free
ice creams, vanilla, light
ice creams, vanilla, light, no sugar added
ice creams, vanilla, light, soft-serve
ice creams, vanilla, rich
imitation cheese, american or cheddar, low cholesterol
incaparina, dry mix (corn and soy flours), unprepared
infant formula, abbott nutrition, alimentum advance, with iron, powder, not reconstituted, with dha and ara
infant formula, abbott nutrition, similac neosure, ready-to-feed, with ara and dha
infant formula, abbott nutrition, similac, advance, with iron, liquid concentrate, not reconstituted
infant formula, abbott nutrition, similac, advance, with iron, powder, not reconstituted
infant formula, abbott nutrition, similac, advance, with iron, ready-to-feed
infant formula, abbott nutrition, similac, alimentum, advance, ready-to-feed, with ara and dha
infant formula, abbott nutrition, similac, alimentum, with iron, ready-to-feed
infant formula, abbott nutrition, similac, expert care, diarrhea, ready- to- feed with ara and dha
infant formula, abbott nutrition, similac, for spit up, powder, with ara and dha
infant formula, abbott nutrition, similac, for spit up, ready-to-feed, with ara and dha
infant formula, abbott nutrition, similac, go and grow, powder, with ara and dha
infant formula, abbott nutrition, similac, go and grow, ready-to-feed, with ara and dha
infant formula, abbott nutrition, similac, isomil, advance with iron, liquid concentrate
infant formula, abbott nutrition, similac, isomil, advance with iron, powder, not reconstituted
infant formula, abbott nutrition, similac, isomil, advance with iron, ready-to-feed
infant formula, abbott nutrition, similac, isomil, with iron, liquid concentrate
infant formula, abbott nutrition, similac, isomil, with iron, powder, not reconstituted
infant formula, abbott nutrition, similac, isomil, with iron, ready-to-feed
infant formula, abbott nutrition, similac, low iron, liquid concentrate, not reconstituted
infant formula, abbott nutrition, similac, low iron, powder, not reconstituted
infant formula, abbott nutrition, similac, low iron, ready-to-feed
infant formula, abbott nutrition, similac, natural care, advance, ready-to-feed, with ara and dha
infant formula, abbott nutrition, similac, neosure, powder, with ara and dha
infant formula, abbott nutrition, similac, pm 60/40, powder not reconstituted
infant formula, abbott nutrition, similac, sensitive (lactose free) ready-to-feed, with ara and dha
infant formula, abbott nutrition, similac, sensitive, (lactose free), liquid concentrate, with ara and dha
infant formula, abbott nutrition, similac, sensitive, (lactose free), powder, with ara and dha
infant formula, abbott nutrition, similac, special care, advance 24, with iron, ready-to-feed, with ara and dha
infant formula, abbott nutrition, similac, with iron, liquid concentrate, not reconstituted
infant formula, abbott nutrition, similac, with iron, powder, not reconstituted
infant formula, abbott nutrition, similac, with iron, ready-to-feed
infant formula, gerber good start 2, gentle plus, powder
infant formula, gerber good start 2, gentle plus, ready-to-feed
infant formula, gerber, good start 2 soy, with iron, powder
infant formula, gerber, good start 2 soy, with iron, ready-to-feed
infant formula, gerber, good start 2, protect plus, powder
infant formula, gerber, good start 2, protect plus, ready-to-feed
infant formula, gerber, good start, protect plus, powder
infant formula, gerber, good start, protect plus, ready-to-feed
infant formula, mead johnson, enfamil gentlease lipil, with iron, prepared from powder
infant formula, mead johnson, enfamil lipil, with iron, ready-to-feed, with ara and dha
infant formula, mead johnson, enfamil, ar lipil, powder, with ara and dha
infant formula, mead johnson, enfamil, ar lipil, ready-to-feed, with ara and dha
infant formula, mead johnson, enfamil, enfacare lipil, ready-to-feed, with ara and dha
infant formula, mead johnson, enfamil, enfacare lipil, with iron, powder, with ara and dha
infant formula, mead johnson, enfamil, enfagrow, gentlease, toddler, lipil, powder
infant formula, mead johnson, enfamil, enfagrow, gentlease, toddler, ready-to-feed
infant formula, mead johnson, enfamil, enfagrow, soy, toddler ready-to-feed
infant formula, mead johnson, enfamil, enfagrow, soy, toddler, lipil, powder
infant formula, mead johnson, enfamil, gentlease, powder
infant formula, mead johnson, enfamil, lactofree lipil, with iron, powder, with ara and dha
infant formula, mead johnson, enfamil, lactofree, lipil, with iron, liquid concentrate, not reconstituted, with ara and dha
infant formula, mead johnson, enfamil, lactofree, ready-to-feed
infant formula, mead johnson, enfamil, lactofree, with iron, powder, not reconstituted
infant formula, mead johnson, enfamil, lipil, low iron, liquid concentrate, with ara and dha
infant formula, mead johnson, enfamil, lipil, low iron, ready to feed, with ara and dha
infant formula, mead johnson, enfamil, lipil, ready-to-feed, with ara and dha
infant formula, mead johnson, enfamil, lipil, with iron, liquid concentrate, with ara and dha
infant formula, mead johnson, enfamil, lipil, with iron, powder, with ara and dha
infant formula, mead johnson, enfamil, low iron, powder, not reconstituted
infant formula, mead johnson, enfamil, low iron, ready-to-feed
infant formula, mead johnson, enfamil, nutramigen aa, ready-to-feed
infant formula, mead johnson, enfamil, nutramigen lipil, with iron, powder, not reconstituted, with ara and dha
infant formula, mead johnson, enfamil, nutramigen, aa lipil, powder, not reconstituted
infant formula, mead johnson, enfamil, nutramigen, lipil, with iron, liquid concentrate not reconstituted, with ara and dha
infant formula, mead johnson, enfamil, nutramigen, lipil, with iron, ready-to-feed, with ara and dha
infant formula, mead johnson, enfamil, nutramigen, with iron, liquid concentrate, not reconstituted
infant formula, mead johnson, enfamil, nutramigen, with iron, powder, not reconstituted
infant formula, mead johnson, enfamil, nutramigen, with iron, ready-to-feed
infant formula, mead johnson, enfamil, premature, 20 calories ready-to-feed
infant formula, mead johnson, enfamil, premature, 20 calories ready-to-feed low iron
infant formula, mead johnson, enfamil, premature, 24 calo ready-to-feed
infant formula, mead johnson, enfamil, premature, 24 calories ready-to-feed low iron
infant formula, mead johnson, enfamil, premium lipil, infant, liquid concentrate, not reconstituted
infant formula, mead johnson, enfamil, premium lipil, infant, powder
infant formula, mead johnson, enfamil, premium, infant, liquid concentrate, not reconstituted
infant formula, mead johnson, enfamil, premium, infant, powder
infant formula, mead johnson, enfamil, premium, infant, ready-to-feed
infant formula, mead johnson, enfamil, premium, newborn, powder
infant formula, mead johnson, enfamil, premium, newborn, ready-to-feed
infant formula, mead johnson, enfamil, prosobee lipil, with iron, powder, not reconstituted, with ara and dha
infant formula, mead johnson, enfamil, prosobee, lipil, liquid concentrate, not reconstituted, with ara and dha
infant formula, mead johnson, enfamil, prosobee, with iron, powder, not reconstituted
infant formula, mead johnson, enfamil, with iron, powder
infant formula, mead johnson, enfamil, with iron, ready-to-feed
infant formula, mead johnson, next step prosobee, powder, not reconstituted
infant formula, mead johnson, next step, prosobee lipil, powder, with ara and dha
infant formula, mead johnson, next step, prosobee, lipil, ready to feed, with ara and dha
infant formula, mead johnson, pregestimil, with iron, powder, not reconstituted
infant formula, mead johnson, pregestimil, with iron, prepared from powder
infant formula, mead johnson, prosobee lipil, with iron, ready to feed, with ara and dha
infant formula, mead johnson, prosobee, with iron, liquid concentrate, not reconstituted
infant formula, mead johnson, prosobee, with iron, ready-to-feed
infant formula, mead johnson,next step prosobee, prepared from powder
infant formula, nestle, good start 2 essentials, with iron, liquid concentrate, not reconstituted
infant formula, nestle, good start 2 essentials, with iron, powder
infant formula, nestle, good start 2 essentials, with iron, ready-to-feed
infant formula, nestle, good start essentials soy, with iron, liquid concentrate, not reconstituted
infant formula, nestle, good start essentials soy, with iron, powder
infant formula, nestle, good start essentials soy, with iron, ready-to-feed
infant formula, nestle, good start soy, with ara and dha, powder
infant formula, nestle, good start soy, with dha and ara, liquid concentrate
infant formula, nestle, good start soy, with dha and ara, ready-to-feed
infant formula, nestle, good start supreme, with iron, dha and ara, prepared from liquid concentrate
infant formula, nestle, good start supreme, with iron, dha and ara, ready-to-feed
infant formula, nestle, good start supreme, with iron, liquid concentrate, not reconstituted
infant formula, nestle, good start supreme, with iron, powder
infant formula, nestle, good start supreme, with iron, ready-to-feed
infant formula, pbm products, store brand, liquid concentrate, not reconstituted
infant formula, pbm products, store brand, powder
infant formula, pbm products, store brand, ready-to-feed
infant formula, pbm products, store brand, soy, liquid concentrate, not reconstituted
infant formula, pbm products, store brand, soy, powder
infant formula, pbm products, store brand, soy, ready-to-feed
interstate brands corp, wonder hamburger rolls
jackfruit, canned, syrup pack
jackfruit, raw
jackson's, old fashioned lemon jumble cookies
jackson's, old fashioned vanilla wafers
jams and preserves
jams and preserves, apricot
jams and preserves, no sugar (with sodium saccharin), any flavor
jams, preserves, marmalade, reduced sugar
jams, preserves, marmalades, sweetened with fruit juice
java-plum, (jambolan), raw
jellies
jellies, no sugar (with sodium saccharin), any flavors
jellies, reduced sugar, home preserved
jellyfish, dried, salted
jerusalem-artichokes, raw
jew's ear, (pepeao), raw
jimmy dean, sausage, egg, and cheese breakfast biscuit, frozen, unprepared
juice, apple and grape blend, with added ascorbic acid
juice, apple, grape and pear blend, with added ascorbic acid and calcium
jujube, chinese, fresh, dried
jujube, raw
jute, potherb, cooked, boiled, drained, with salt
jute, potherb, cooked, boiled, drained, without salt
jute, potherb, raw
kale, cooked, boiled, drained, with salt
kale, cooked, boiled, drained, without salt
kale, frozen, cooked, boiled, drained, with salt
kale, frozen, cooked, boiled, drained, without salt
kale, frozen, unprepared
kale, raw
kale, scotch, cooked, boiled, drained, with salt
kale, scotch, cooked, boiled, drained, without salt
kale, scotch, raw
kanpyo, (dried gourd strips)
kashi black bean mango, frozen, unprepared
kashi italian vegetable medley pasta, frozen, unprepared
kashi mayan harvest bake, frozen, unprepared
kashi mushroom & asparagus risotto, frozen, unprepared
kashi pesto pasta primavera, frozen, unprepared
kashi pizza, greek tzatziki, single serve, frozen, unprepared
kashi pizza, margherita, frozen, unprepared
kashi pizza, mediterranean, frozen, unprepared
kashi pizza, mushroom and spinach, single serve, frozen, unprepared
kashi pizza, mushroom trio & spinach, frozen, unprepared
kashi pizza, roasted vegetable, frozen, unprepared
kashi pizza, tikka masala, single serve, frozen, unprepared
kashi spicy black bean enchilada, frozen, unprepared
kashi spinach artichoke pasta, frozen, unprepared
kashi three cheese penne, frozen, unprepared
kashi three cheese ravioli with mediterranean tomato sauce, frozen, unprepared
kashi, blueberry waffle
kashi, chicken and chipotle bbq sauce with mango, frozen entree
kashi, chicken enchilada with ancho sauce, frozen entree
kashi, chicken florentine, frozen entree
kashi, chicken pasta pomodoro, frozen entree
kashi, h2h woven wheat cracker, original
kashi, h2h woven wheat cracker, roasted garlic
kashi, lemongrass coconut chicken, frozen entree
kashi, original waffle
kashi, pilaf, 7 whole grain, unprepared
kashi, red curry chicken, frozen entree
kashi, southwest style chicken, frozen entree
kashi, steam meal, chicken fettuccine, frozen entree
kashi, steam meal, roasted garlic chicken farfalle, frozen entree
kashi, steam meal, sesame chicken, frozen entree
kashi, sweet and sour chicken, frozen entree
kashi, tlc, country cheddar crackers
kashi, tlc, fire roasted vegetable crackers
kashi, tlc, happy trail mix cookies
kashi, tlc, honey sesame crackers
kashi, tlc, oatmeal dark chocolate cookies
kashi, tlc, oatmeal raisin flax cookies
kashi, tlc, original 7-grain crackers
kashi, tlc, pita crisps, sea salt
kashi, tlc, pita crisps, zesty salsa
kashi, tlc, toasted asiago crackers
kashi, tuscan veggie bake, frozen entree
keebler, 100 calorie right bites, chips deluxe, chocolate chip cookies
keebler, 100 calorie right bites, fudge shoppe, cookies 'n creme
keebler, 100 calorie right bites, fudge shoppe, dark chocolate fudge stripes cookies
keebler, 100 calorie right bites, fudge shoppe, fudge covered pretzels
keebler, 100 calorie right bites, fudge shoppe, mini brownies
keebler, 100 calorie right bites, fudge shoppe, mini fudge grahams cookies
keebler, 100 calorie right bites, fudge shoppe, mini fudge stripes cookies
keebler, 100 calorie right bites, fudge shoppe, mini mints grasshopper cookies
keebler, 100 calorie right bites, sandies shortbread cookies
keebler, 100 calorie right bites, sandies shortbread cookies, fudge dipped
keebler, 100 calorie right bites, white fudge dipped pretzels
keebler, almond crescents cookies, holiday
keebler, animals, cookies
keebler, animals, crackers
keebler, animals, frosted cookies
keebler, animals, iced cookies
keebler, baker's treasures, chocolate chip cookie, soft
keebler, baker's treasures, oatmeal raisin cookie, soft
keebler, cheese & cheddar sandwich crackers
keebler, cheese & peanut butter sandwich crackers
keebler, cheese on wheat sandwich crackers
keebler, chips deluxe, chocolate lovers cookies
keebler, chips deluxe, chocolate malt chunk cookies
keebler, chips deluxe, coconut cookies
keebler, chips deluxe, dark chocolate chunk cookies
keebler, chips deluxe, mini chocolate chip cookies
keebler, chips deluxe, oatmeal chocolate chip cookies
keebler, chips deluxe, original chocolate chip cookies
keebler, chips deluxe, peanut butter cups cookies
keebler, chips deluxe, rainbow chocolate chip cookies
keebler, chips deluxe, rainbow chocolate chip cookies, bite size
keebler, chips deluxe, soft 'n chewy chocolate chip cookies
keebler, cinnamon toast grahams
keebler, club & cheddar sandwich crackers
keebler, club crackers, snack sticks, honey wheat
keebler, club crackers, snack sticks, original
keebler, club, dash of salt crackers
keebler, club, minis multigrain crackers
keebler, club, minis original crackers
keebler, club, multigrain crackers
keebler, club, original crackers
keebler, club, reduced fat crackers
keebler, country style oatmeal cookies with raisins
keebler, danish wedding cookies
keebler, e.l. fudge, butter flavored cookies
keebler, e.l. fudge, double stuffed cookies
keebler, fudge shoppe, caramel filled cookies
keebler, fudge shoppe, cheesecake middles, dark chocolate
keebler, fudge shoppe, cheesecake middles, original graham cookies
keebler, fudge shoppe, coconut dreams cookies
keebler, fudge shoppe, deluxe grahams cookies
keebler, fudge shoppe, fudge grahams, 1/2 dipped, reduced fat
keebler, fudge shoppe, fudge sticks
keebler, fudge shoppe, fudge sticks, peanut butter
keebler, fudge shoppe, fudge stripes, dark chocolate
keebler, fudge shoppe, fudge stripes, holiday/spiderman
keebler, fudge shoppe, fudge stripes, mini
keebler, fudge shoppe, fudge stripes, oatmeal
keebler, fudge shoppe, fudge stripes, original
keebler, fudge shoppe, fudge-dipped ice cream cups
keebler, fudge shoppe, grasshopper cookies, fudge mint
keebler, fudge shoppe, jumbo fudge sticks, peanut butter
keebler, fudge shoppe, jumbo fudge sticks, vanilla
keebler, fudge shoppe, magic middles fudge filled cookies, original
keebler, fudge shoppe, magic middles fudge filled cookies, peanut butter
keebler, fudge shoppe, merry mint patties, holiday
keebler, fudge shoppe, mint creme middles, chocolate graham cookies
keebler, fudge shoppe, peanut creme filled cookies
keebler, fudge shoppe, triple fudge filled cookies
keebler, gingerbread men cookies, holiday
keebler, grahams, cinnamon crisp
keebler, gripz, chips deluxe, chocolate chip cookies, bite-size
keebler, gripz, chips deluxe, rainbow chocolate chip cookies, bite-size
keebler, gripz, chocolate chip grahams, bite-size
keebler, gripz, cinnamon grahams, bite-size
keebler, holiday jingles cookies
keebler, iced oatmeal cookies
keebler, keebler chocolate graham selects
keebler, oatmeal cookies
keebler, ready crust, chocolate pie crust
keebler, ready crust, graham pie crust (10"), reduced fat
keebler, ready crust, shortbread pie crust
keebler, sandies, cashew shortbread cookies
keebler, sandies, chocolate chip & pecan shortbread cookies
keebler, sandies, dark chocolate almond shortbread cookies
keebler, sandies, pecan shortbread cookies
keebler, sandies, pecan shortbread cookies, bite size
keebler, sandies, pecan shortbread cookies, reduced fat
keebler, sandies, simply shortbread cookies
keebler, soft batch, chocolate chip cookies
keebler, sugar cones
keebler, sweet cremes cookies
keebler, toast & peanut butter sandwich crackers
keebler, toasted coconut cookies
keebler, toasteds, buttercrisps crackers
keebler, toasteds, onion crackers
keebler, toasteds, party pack cracker assortment
keebler, toasteds, sesame crackers
keebler, toasteds, wheat crackers
keebler, town house, bistro multigrain crackers
keebler, town house, flatbread crisps, sea salt and olive oil crackers
keebler, town house, flipsides, pretzel crackers, cheese
keebler, town house, flipsides, pretzel crackers, garlic herb
keebler, town house, flipsides, pretzel crackers, original
keebler, town house, flipsides, pretzel crackers, reduced fat
keebler, town house, original crackers
keebler, town house, reduced fat crackers
keebler, town house, toppers, garlic herb crackers
keebler, town house, toppers, multigrain crackers
keebler, town house, toppers, original crackers
keebler, town house, wheat crackers
keebler, traditions, iced lemonade cookies
keebler, traditions, iced oatmeal cookies
keebler, vanilla wafers
keebler, vanilla wafers minis, rainbow
keebler, vienna fingers with creme filling
keebler, vienna fingers with creme filling, reduced fat
keebler, waffle bowls
keebler, waffle cones
keebler, wheatables, honey wheat crackers
keebler, wheatables, nut crisp crackers, roasted almond
keebler, wheatables, nut crisp crackers, toasted pecan
keebler, zesta, export sodas crackers
keebler, zesta, saltines with whole wheat
keebler, zesta, saltines, original
kefir, lowfat, plain, lifeway
kefir, lowfat, strawberry, lifeway
keikitos (muffins), latino bakery item
kellogg's eggo lowfat blueberry nutri-grain waffles
kellogg's, all-bran, garlic and herb crackers
kellogg's, all-bran, multigrain crackers
kellogg's, beanatural, original 3-bean chips
kellogg's, cinnabon, pancakes, caramel
kellogg's, cinnabon, pancakes, original
kellogg's, corn flakes crumbs
kellogg's, eggo minis, pancakes, buttermilk
kellogg's, eggo protein, waffles, homestyle
kellogg's, eggo seasons, waffles, pumpkin spice
kellogg's, eggo, biscuit scramblers, bacon, egg & cheese
kellogg's, eggo, biscuit scramblers, egg & cheese
kellogg's, eggo, fiberplus waffles, buttermilk
kellogg's, eggo, fiberplus waffles, chocolate chip
kellogg's, eggo, french toaster sticks, cinnamon
kellogg's, eggo, french toaster sticks, original
kellogg's, eggo, mini muffin tops, blueberry
kellogg's, eggo, mini muffin tops, chocolate chip
kellogg's, eggo, nutri-grain frozen fruit pizza, mixed berry granola
kellogg's, eggo, nutri-grain frozen fruit pizza, strawberry granola
kellogg's, eggo, nutri-grain, waffles, blueberry
kellogg's, eggo, nutri-grain, waffles, honey oat
kellogg's, eggo, nutri-grain, waffles, low fat
kellogg's, eggo, nutri-grain, waffles, original
kellogg's, eggo, pancakes, blueberry
kellogg's, eggo, pancakes, chocolate chip
kellogg's, eggo, thick & fluffy, waffles, brown sugar
kellogg's, eggo, thick & fluffy, waffles, original
kellogg's, eggo, wafflers, brown sugar cinnamon roll
kellogg's, eggo, wafflers, strawberry strudel
kellogg's, eggo, waffles, blueberry
kellogg's, eggo, waffles, buttermilk
kellogg's, eggo, waffles, chocolate chip
kellogg's, eggo, waffles, cinnamon toast
kellogg's, eggo, waffles, french toast
kellogg's, eggo, waffles, homestyle
kellogg's, eggo, waffles, homestyle, low fat
kellogg's, eggo, waffles, strawberry
kellogg's, pop-tarts mini crisps, cinnamon brown sugar baked bites
kellogg's, pop-tarts mini crisps, frosted chocolate baked bites
kellogg's, pop-tarts mini crisps, frosted strawberry baked bites
kellogg's, pop-tarts, chocolate chip cookie dough toaster pastries
kellogg's, pop-tarts, frosted apple strudel toaster pastries
kellogg's, pop-tarts, frosted blueberry muffin toaster pastries
kellogg's, pop-tarts, frosted cinnamon roll toaster pastries
kellogg's, pop-tarts, frosted confetti cake toaster pastries
kellogg's, pop-tarts, frosted cookies & creme toaster pastries
kellogg's, pop-tarts, frosted orange cream toaster pastries
kellogg's, pop-tarts, frosted pumpkin pie toaster pastries
kellogg's, pop-tarts, frosted spring berry toaster pastries
kellogg's, pop-tarts, frosted sugar cookie toaster pastries
kellogg's, pop-tarts, frosted waffle cone toaster pastries
kellogg's, pop-tarts, frosted wild fruit fusion toaster pastries
kellogg's, pop-tarts, frosted wild grape toaster pastries
kellogg's, pop-tarts, frosted wild strawberry toaster pastries
kellogg's, pop-tarts, gingerbread toaster pastries
kellogg's, pop-tarts, ice cream shoppe frosted hot fudge sundae toaster pastries
kellogg's, pop-tarts, ice cream shoppe frosted ice creme sandwich toaster pastries
kellogg's, pop-tarts, ice cream shoppe frosted rainbow chip toaster pastries
kellogg's, pop-tarts, ice cream shoppe frosted strawberry milkshake toaster pastries
kellogg's, pop-tarts, ice cream shoppe frosted vanilla milkshake toaster pastries
kellogg's, pop-tarts, yum-azing vanilla milkshake toaster pastries
kellogg's, simply eggo, original
kellogg's, special k, cracker chips, cheddar
kellogg's, special k, cracker chips, sea salt
kellogg's, special k, cracker chips, sour cream & onion
kellogg's, special k, cracker chips, southwest ranch
kellogg's, special k, multigrain crackers
kellogg's, special k, savory herb crackers
kellogg, kellog's nutri-grain cereal bars, mixed berry
kellogg, kellogg's eggo, buttermilk pancake
kfc, biscuit
kfc, coleslaw
kfc, crispy chicken strips
kfc, fried chicken, extra crispy, breast, meat and skin with breading
kfc, fried chicken, extra crispy, breast, meat only, skin and breading removed
kfc, fried chicken, extra crispy, drumstick, meat and skin with breading
kfc, fried chicken, extra crispy, drumstick, meat only, skin and breading removed
kfc, fried chicken, extra crispy, skin and breading
kfc, fried chicken, extra crispy, thigh, meat and skin with breading
kfc, fried chicken, extra crispy, thigh, meat only, skin and breading removed
kfc, fried chicken, extra crispy, wing, meat and skin with breading
kfc, fried chicken, extra crispy, wing, meat only, skin and breading removed
kfc, fried chicken, original recipe, breast, meat and skin with breading
kfc, fried chicken, original recipe, breast, meat only, skin and breading removed
kfc, fried chicken, original recipe, drumstick, meat and skin with breading
kfc, fried chicken, original recipe, drumstick, meat only, skin and breading removed
kfc, fried chicken, original recipe, skin and breading
kfc, fried chicken, original recipe, thigh, meat and skin with breading
kfc, fried chicken, original recipe, thigh, meat only, skin and breading removed
kfc, fried chicken, original recipe, wing, meat and skin with breading
kfc, fried chicken, original recipe, wing, meat only, skin and breading removed
kfc, popcorn chicken
kielbasa, fully cooked, grilled
kielbasa, fully cooked, pan-fried
kielbasa, fully cooked, unheated
kielbasa, polish, turkey and beef, smoked
kiwifruit, green, raw
kiwifruit, zespri sungold, raw
knackwurst, knockwurst, pork, beef
kohlrabi, cooked, boiled, drained, with salt
kohlrabi, cooked, boiled, drained, without salt
kohlrabi, raw
kraft breakstone's free fat free sour cream
kraft breakstone's reduced fat sour cream
kraft cheez whiz light pasteurized process cheese product
kraft cheez whiz pasteurized process cheese sauce
kraft foods, shake 'n' bake original recipe, coating for pork, dry
kraft free singles american nonfat pasteurized process cheese product
kraft velveeta light reduced fat pasteurized process cheese product
kraft velveeta pasteurized process cheese spread
kraft, stove top stuffing mix chicken flavor
kumquats, raw
lamb, australian, ground,  85% lean / 15% fat, raw
lamb, australian, imported, fresh, composite of trimmed retail cuts, separable lean and fat, trimmed to 1/8" fat, cooked
lamb, australian, imported, fresh, composite of trimmed retail cuts, separable lean and fat, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, composite of trimmed retail cuts, separable lean only, trimmed to 1/8" fat, cooked
lamb, australian, imported, fresh, composite of trimmed retail cuts, separable lean only, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, external fat, cooked
lamb, australian, imported, fresh, external fat, raw
lamb, australian, imported, fresh, foreshank, separable lean and fat, trimmed to 1/8" fat, cooked, braised
lamb, australian, imported, fresh, foreshank, separable lean and fat, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, foreshank, separable lean only, trimmed to 1/8" fat, cooked, braised
lamb, australian, imported, fresh, foreshank, separable lean only, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, leg, bottom, boneless, separable lean and fat, trimmed to 1/8" fat, cooked, roasted
lamb, australian, imported, fresh, leg, bottom, boneless, separable lean and fat, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, leg, bottom, boneless, separable lean only, trimmed to 1/8" fat, cooked, roasted
lamb, australian, imported, fresh, leg, bottom, boneless, separable lean only, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, leg, center slice, bone-in, separable lean and fat, trimmed to 1/8" fat, cooked, broiled
lamb, australian, imported, fresh, leg, center slice, bone-in, separable lean and fat, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, leg, center slice, bone-in, separable lean only, trimmed to 1/8" fat, cooked, broiled
lamb, australian, imported, fresh, leg, center slice, bone-in, separable lean only, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, leg, hindshank, heel on, bone-in, separable lean and fat, trimmed to 1/8" fat, cooked, braised
lamb, australian, imported, fresh, leg, hindshank, heel on, bone-in, separable lean and fat, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, leg, hindshank, heel on, bone-in, separable lean only, trimmed to 1/8" fat, cooked, braised
lamb, australian, imported, fresh, leg, hindshank, heel on, bone-in, separable lean only, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, leg, shank half, separable lean and fat, trimmed to 1/8" fat, cooked, roasted
lamb, australian, imported, fresh, leg, shank half, separable lean and fat, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, leg, shank half, separable lean only, trimmed to 1/8" fat, cooked, roasted
lamb, australian, imported, fresh, leg, shank half, separable lean only, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, leg, sirloin chops, boneless, separable lean and fat, trimmed to 1/8" fat, cooked, broiled
lamb, australian, imported, fresh, leg, sirloin chops, boneless, separable lean and fat, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, leg, sirloin chops, boneless, separable lean only, trimmed to 1/8" fat, cooked, broiled
lamb, australian, imported, fresh, leg, sirloin chops, boneless, separable lean only, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, leg, sirloin half, boneless, separable lean and fat, trimmed to 1/8" fat, cooked, roasted
lamb, australian, imported, fresh, leg, sirloin half, boneless, separable lean and fat, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, leg, sirloin half, boneless, separable lean only, trimmed to 1/8" fat, cooked, roasted
lamb, australian, imported, fresh, leg, sirloin half, boneless, separable lean only, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, leg, trotter off, bone-in, separable lean and fat, trimmed to 1/8" fat, cooked, roasted
lamb, australian, imported, fresh, leg, trotter off, bone-in, separable lean and fat, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, leg, trotter off, bone-in, separable lean only, trimmed to 1/8" fat, cooked, roasted
lamb, australian, imported, fresh, leg, trotter off, bone-in, separable lean only, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, leg, whole (shank and sirloin), separable lean and fat, trimmed to 1/8" fat, cooked, roasted
lamb, australian, imported, fresh, leg, whole (shank and sirloin), separable lean and fat, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, leg, whole (shank and sirloin), separable lean only, trimmed to 1/8" fat, cooked, roasted
lamb, australian, imported, fresh, leg, whole (shank and sirloin), separable lean only, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, loin, separable lean and fat, trimmed to 1/8" fat, cooked, broiled
lamb, australian, imported, fresh, loin, separable lean and fat, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, loin, separable lean only, trimmed to 1/8" fat, cooked, broiled
lamb, australian, imported, fresh, loin, separable lean only, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, rack, roast, frenched, bone-in, separable lean and fat, trimmed to 1/8" fat, cooked, roasted
lamb, australian, imported, fresh, rack, roast, frenched, bone-in, separable lean only, trimmed to 1/8" fat, cooked, roasted
lamb, australian, imported, fresh, rack, roast, frenched, denuded, bone-in, separable lean and fat, trimmed to 0" fat, cooked, roasted
lamb, australian, imported, fresh, rack, roast, frenched, denuded, bone-in, separable lean only, trimmed to 0" fat, cooked, roasted
lamb, australian, imported, fresh, rib chop, frenched, bone-in, separable lean and fat, trimmed to 1/8" fat, cooked, grilled
lamb, australian, imported, fresh, rib chop, frenched, bone-in, separable lean only, trimmed to 1/8" fat, cooked, grilled
lamb, australian, imported, fresh, rib chop, frenched, denuded, bone-in, separable lean and fat, trimmed to 0" fat, cooked, grilled
lamb, australian, imported, fresh, rib chop, frenched, denuded, bone-in, separable lean only, trimmed to 0" fat, cooked, grilled
lamb, australian, imported, fresh, rib chop/rack roast, frenched, bone-in, separable lean and fat, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, rib chop/rack roast, frenched, bone-in, separable lean only, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, seam fat, cooked
lamb, australian, imported, fresh, seam fat, raw
lamb, australian, imported, fresh, separable fat, cooked
lamb, australian, imported, fresh, separable fat, raw
lamb, australian, imported, fresh, shoulder ,blade, separable lean only, trimmed to 1/8" fat, cooked, broiled
lamb, australian, imported, fresh, shoulder, arm, separable lean and fat, trimmed to 1/8" fat, cooked, braised
lamb, australian, imported, fresh, shoulder, arm, separable lean and fat, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, shoulder, arm, separable lean only,   trimmed to 1/8" fat, cooked, braised
lamb, australian, imported, fresh, shoulder, arm, separable lean only, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, shoulder, blade, separable lean and fat, trimmed to 1/8" fat, cooked, broiled
lamb, australian, imported, fresh, shoulder, blade, separable lean and fat, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, shoulder, blade, separable lean only, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, shoulder, whole (arm and blade), separable lean and fat, trimmed to 1/8" fat, cooked
lamb, australian, imported, fresh, shoulder, whole (arm and blade), separable lean and fat, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, shoulder, whole (arm and blade), separable lean only,   trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, shoulder, whole (arm and blade), separable lean only, trimmed to 1/8" fat, cooked
lamb, australian, imported, fresh, tenderloin, boneless, separable lean and fat, trimmed to 1/8" fat, cooked, roasted
lamb, australian, imported, fresh, tenderloin, boneless, separable lean and fat, trimmed to 1/8" fat, raw
lamb, australian, imported, fresh, tenderloin, boneless, separable lean only, trimmed to 1/8" fat, cooked, roasted
lamb, australian, imported, fresh, tenderloin, boneless, separable lean only, trimmed to 1/8" fat, raw
lamb, domestic, composite of trimmed retail cuts, separable fat, trimmed to 1/4" fat, choice, cooked
lamb, domestic, composite of trimmed retail cuts, separable fat, trimmed to 1/4" fat, choice, raw
lamb, domestic, composite of trimmed retail cuts, separable lean and fat, trimmed to 1/4" fat, choice, cooked
lamb, domestic, composite of trimmed retail cuts, separable lean and fat, trimmed to 1/4" fat, choice, raw
lamb, domestic, composite of trimmed retail cuts, separable lean and fat, trimmed to 1/8" fat, choice, cooked
lamb, domestic, composite of trimmed retail cuts, separable lean and fat, trimmed to 1/8" fat, choice, raw
lamb, domestic, composite of trimmed retail cuts, separable lean only, trimmed to 1/4" fat, choice, cooked
lamb, domestic, composite of trimmed retail cuts, separable lean only, trimmed to 1/4" fat, choice, raw
lamb, domestic, cubed for stew or kabob (leg and shoulder), separable lean only, trimmed to 1/4" fat, cooked, braised
lamb, domestic, cubed for stew or kabob (leg and shoulder), separable lean only, trimmed to 1/4" fat, cooked, broiled
lamb, domestic, cubed for stew or kabob (leg and shoulder), separable lean only, trimmed to 1/4" fat, raw
lamb, domestic, foreshank, separable lean and fat, trimmed to 1/4" fat, choice, cooked, braised
lamb, domestic, foreshank, separable lean and fat, trimmed to 1/4" fat, choice, raw
lamb, domestic, foreshank, separable lean and fat, trimmed to 1/8" fat, choice, raw
lamb, domestic, foreshank, separable lean and fat, trimmed to 1/8" fat, cooked, braised
lamb, domestic, foreshank, separable lean only, trimmed to 1/4" fat, choice, cooked, braised
lamb, domestic, foreshank, separable lean only, trimmed to 1/4" fat, choice, raw
lamb, domestic, leg, shank half, separable lean and fat, trimmed to 1/4" fat, choice, cooked, roasted
lamb, domestic, leg, shank half, separable lean and fat, trimmed to 1/4" fat, choice, raw
lamb, domestic, leg, shank half, separable lean and fat, trimmed to 1/8" fat, choice, cooked, roasted
lamb, domestic, leg, shank half, separable lean and fat, trimmed to 1/8" fat, choice, raw
lamb, domestic, leg, shank half, separable lean only, trimmed to 1/4" fat, choice, cooked, roasted
lamb, domestic, leg, shank half, separable lean only, trimmed to 1/4" fat, choice, raw
lamb, domestic, leg, sirloin half, separable lean and fat, trimmed to 1/4" fat, choice, cooked, roasted
lamb, domestic, leg, sirloin half, separable lean and fat, trimmed to 1/4" fat, choice, raw
lamb, domestic, leg, sirloin half, separable lean and fat, trimmed to 1/8" fat, choice, cooked, roasted
lamb, domestic, leg, sirloin half, separable lean and fat, trimmed to 1/8" fat, choice, raw
lamb, domestic, leg, sirloin half, separable lean only, trimmed to 1/4" fat, choice, cooked, roasted
lamb, domestic, leg, sirloin half, separable lean only, trimmed to 1/4" fat, choice, raw
lamb, domestic, leg, whole (shank and sirloin), separable lean and fat, trimmed to 1/4" fat, choice, cooked, roasted
lamb, domestic, leg, whole (shank and sirloin), separable lean and fat, trimmed to 1/4" fat, choice, raw
lamb, domestic, leg, whole (shank and sirloin), separable lean and fat, trimmed to 1/8" fat, choice, cooked, roasted
lamb, domestic, leg, whole (shank and sirloin), separable lean and fat, trimmed to 1/8" fat, choice, raw
lamb, domestic, leg, whole (shank and sirloin), separable lean only, trimmed to 1/4" fat, choice, cooked, roasted
lamb, domestic, leg, whole (shank and sirloin), separable lean only, trimmed to 1/4" fat, choice, raw
lamb, domestic, loin, separable lean and fat, trimmed to 1/4" fat, choice, cooked, broiled
lamb, domestic, loin, separable lean and fat, trimmed to 1/4" fat, choice, cooked, roasted
lamb, domestic, loin, separable lean and fat, trimmed to 1/4" fat, choice, raw
lamb, domestic, loin, separable lean and fat, trimmed to 1/8" fat, choice, cooked, broiled
lamb, domestic, loin, separable lean and fat, trimmed to 1/8" fat, choice, cooked, roasted
lamb, domestic, loin, separable lean and fat, trimmed to 1/8" fat, choice, raw
lamb, domestic, loin, separable lean only, trimmed to 1/4" fat, choice, cooked, broiled
lamb, domestic, loin, separable lean only, trimmed to 1/4" fat, choice, cooked, roasted
lamb, domestic, loin, separable lean only, trimmed to 1/4" fat, choice, raw
lamb, domestic, rib, separable lean and fat, trimmed to 1/4" fat, choice, cooked, broiled
lamb, domestic, rib, separable lean and fat, trimmed to 1/4" fat, choice, cooked, roasted
lamb, domestic, rib, separable lean and fat, trimmed to 1/4" fat, choice, raw
lamb, domestic, rib, separable lean and fat, trimmed to 1/8" fat, choice, cooked, broiled
lamb, domestic, rib, separable lean and fat, trimmed to 1/8" fat, choice, cooked, roasted
lamb, domestic, rib, separable lean and fat, trimmed to 1/8" fat, choice, raw
lamb, domestic, rib, separable lean only, trimmed to 1/4" fat, choice, cooked, broiled
lamb, domestic, rib, separable lean only, trimmed to 1/4" fat, choice, cooked, roasted
lamb, domestic, rib, separable lean only, trimmed to 1/4" fat, choice, raw
lamb, domestic, shoulder, arm, separable lean and fat, trimmed to 1/4" fat, choice, cooked, braised
lamb, domestic, shoulder, arm, separable lean and fat, trimmed to 1/4" fat, choice, cooked, broiled
lamb, domestic, shoulder, arm, separable lean and fat, trimmed to 1/4" fat, choice, cooked, roasted
lamb, domestic, shoulder, arm, separable lean and fat, trimmed to 1/4" fat, choice, raw
lamb, domestic, shoulder, arm, separable lean and fat, trimmed to 1/8" fat, choice, cooked, braised
lamb, domestic, shoulder, arm, separable lean and fat, trimmed to 1/8" fat, choice, raw
lamb, domestic, shoulder, arm, separable lean and fat, trimmed to 1/8" fat, choice, roasted
lamb, domestic, shoulder, arm, separable lean and fat, trimmed to 1/8" fat, cooked, broiled
lamb, domestic, shoulder, arm, separable lean only, trimmed to 1/4" fat, choice, cooked, braised
lamb, domestic, shoulder, arm, separable lean only, trimmed to 1/4" fat, choice, cooked, broiled
lamb, domestic, shoulder, arm, separable lean only, trimmed to 1/4" fat, choice, cooked, roasted
lamb, domestic, shoulder, arm, separable lean only, trimmed to 1/4" fat, choice, raw
lamb, domestic, shoulder, blade, separable lean and fat, trimmed to 1/4" fat, choice, cooked, braised
lamb, domestic, shoulder, blade, separable lean and fat, trimmed to 1/4" fat, choice, cooked, broiled
lamb, domestic, shoulder, blade, separable lean and fat, trimmed to 1/4" fat, choice, cooked, roasted
lamb, domestic, shoulder, blade, separable lean and fat, trimmed to 1/4" fat, choice, raw
lamb, domestic, shoulder, blade, separable lean and fat, trimmed to 1/8" fat, choice, cooked, braised
lamb, domestic, shoulder, blade, separable lean and fat, trimmed to 1/8" fat, choice, cooked, broiled
lamb, domestic, shoulder, blade, separable lean and fat, trimmed to 1/8" fat, choice, cooked, roasted
lamb, domestic, shoulder, blade, separable lean and fat, trimmed to 1/8" fat, choice, raw
lamb, domestic, shoulder, blade, separable lean only, trimmed to 1/4" fat, choice, cooked, braised
lamb, domestic, shoulder, blade, separable lean only, trimmed to 1/4" fat, choice, cooked, broiled
lamb, domestic, shoulder, blade, separable lean only, trimmed to 1/4" fat, choice, cooked, roasted
lamb, domestic, shoulder, blade, separable lean only, trimmed to 1/4" fat, choice, raw
lamb, domestic, shoulder, whole (arm and blade), separable lean and fat, trimmed to 1/4" fat, choice, cooked, braised
lamb, domestic, shoulder, whole (arm and blade), separable lean and fat, trimmed to 1/4" fat, choice, cooked, broiled
lamb, domestic, shoulder, whole (arm and blade), separable lean and fat, trimmed to 1/4" fat, choice, cooked, roasted
lamb, domestic, shoulder, whole (arm and blade), separable lean and fat, trimmed to 1/4" fat, choice, raw
lamb, domestic, shoulder, whole (arm and blade), separable lean and fat, trimmed to 1/8" fat, choice, cooked, braised
lamb, domestic, shoulder, whole (arm and blade), separable lean and fat, trimmed to 1/8" fat, choice, cooked, broiled
lamb, domestic, shoulder, whole (arm and blade), separable lean and fat, trimmed to 1/8" fat, choice, cooked, roasted
lamb, domestic, shoulder, whole (arm and blade), separable lean and fat, trimmed to 1/8" fat, choice, raw
lamb, domestic, shoulder, whole (arm and blade), separable lean only, trimmed to 1/4" fat, choice, cooked, braised
lamb, domestic, shoulder, whole (arm and blade), separable lean only, trimmed to 1/4" fat, choice, cooked, broiled
lamb, domestic, shoulder, whole (arm and blade), separable lean only, trimmed to 1/4" fat, choice, cooked, roasted
lamb, domestic, shoulder, whole (arm and blade), separable lean only, trimmed to 1/4" fat, choice, raw
lamb, ground, cooked, broiled
lamb, ground, raw
lamb, new zealand, imported, brains, cooked, soaked and fried
lamb, new zealand, imported, brains, raw
lamb, new zealand, imported, breast, separable lean only, cooked, braised
lamb, new zealand, imported, breast, separable lean only, raw
lamb, new zealand, imported, chump, boneless, separable lean only, cooked, fast roasted
lamb, new zealand, imported, chump, boneless, separable lean only, raw
lamb, new zealand, imported, flap, boneless, separable lean and fat, cooked, braised
lamb, new zealand, imported, flap, boneless, separable lean and fat, raw
lamb, new zealand, imported, flap, boneless, separable lean only, cooked, braised
lamb, new zealand, imported, flap, boneless, separable lean only, raw
lamb, new zealand, imported, fore-shank, separable lean and fat, cooked, braised
lamb, new zealand, imported, fore-shank, separable lean and fat, raw
lamb, new zealand, imported, fore-shank, separable lean only, cooked, braised
lamb, new zealand, imported, fore-shank, separable lean only, raw
lamb, new zealand, imported, frozen, composite of trimmed retail cuts, separable fat, cooked
lamb, new zealand, imported, frozen, composite of trimmed retail cuts, separable fat, raw
lamb, new zealand, imported, frozen, composite of trimmed retail cuts, separable lean and fat, cooked
lamb, new zealand, imported, frozen, composite of trimmed retail cuts, separable lean and fat, raw
lamb, new zealand, imported, frozen, composite of trimmed retail cuts, separable lean and fat, trimmed to 1/8" fat, cooked
lamb, new zealand, imported, frozen, composite of trimmed retail cuts, separable lean and fat, trimmed to 1/8" fat, raw
lamb, new zealand, imported, frozen, composite of trimmed retail cuts, separable lean only, cooked
lamb, new zealand, imported, frozen, composite of trimmed retail cuts, separable lean only, raw
lamb, new zealand, imported, frozen, foreshank, separable lean and fat, trimmed to 1/8" fat, cooked, braised
lamb, new zealand, imported, frozen, foreshank, separable lean and fat, trimmed to 1/8" fat, raw
lamb, new zealand, imported, frozen, leg, whole (shank and sirloin), separable lean and fat, cooked, roasted
lamb, new zealand, imported, frozen, leg, whole (shank and sirloin), separable lean and fat, trimmed to 1/8" fat, cooked, roasted
lamb, new zealand, imported, frozen, leg, whole (shank and sirloin), separable lean and fat, trimmed to 1/8" fat, raw
lamb, new zealand, imported, frozen, leg, whole (shank and sirloin), separable lean only, cooked, roasted
lamb, new zealand, imported, frozen, loin, separable lean and fat, cooked, broiled
lamb, new zealand, imported, frozen, loin, separable lean and fat, trimmed to 1/8" fat, cooked, broiled
lamb, new zealand, imported, frozen, loin, separable lean and fat, trimmed to 1/8" fat, raw
lamb, new zealand, imported, frozen, loin, separable lean only, cooked, broiled
lamb, new zealand, imported, frozen, rib, separable lean and fat, trimmed to 1/8" fat, cooked, roasted
lamb, new zealand, imported, frozen, rib, separable lean and fat, trimmed to 1/8" fat, raw
lamb, new zealand, imported, frozen, shoulder, whole (arm and blade), separable lean and fat, cooked, braised
lamb, new zealand, imported, frozen, shoulder, whole (arm and blade), separable lean and fat, trimmed to 1/8" fat, cooked, braised
lamb, new zealand, imported, frozen, shoulder, whole (arm and blade), separable lean and fat, trimmed to 1/8" fat, raw
lamb, new zealand, imported, frozen, shoulder, whole (arm and blade), separable lean only, cooked, braised
lamb, new zealand, imported, ground lamb, cooked, braised
lamb, new zealand, imported, ground lamb, raw
lamb, new zealand, imported, heart, cooked, soaked and simmered
lamb, new zealand, imported, heart, raw
lamb, new zealand, imported, hind-shank, separable lean and fat, cooked, braised
lamb, new zealand, imported, hind-shank, separable lean and fat, raw
lamb, new zealand, imported, hind-shank, separable lean only, cooked, braised
lamb, new zealand, imported, hind-shank, separable lean only, raw
lamb, new zealand, imported, intermuscular fat, cooked
lamb, new zealand, imported, intermuscular fat, raw
lamb, new zealand, imported, kidney, cooked, soaked and fried
lamb, new zealand, imported, kidney, raw
lamb, new zealand, imported, leg chop/steak, bone-in, separable lean and fat, cooked, fast fried
lamb, new zealand, imported, leg chop/steak, bone-in, separable lean and fat, raw
lamb, new zealand, imported, leg chop/steak, bone-in, separable lean only, cooked, fast fried
lamb, new zealand, imported, leg chop/steak, bone-in, separable lean only, raw
lamb, new zealand, imported, liver, cooked, soaked and fried
lamb, new zealand, imported, liver, raw
lamb, new zealand, imported, loin chop, separable lean and fat, cooked, fast fried
lamb, new zealand, imported, loin chop, separable lean and fat, raw
lamb, new zealand, imported, loin chop, separable lean only, cooked, fast fried
lamb, new zealand, imported, loin chop, separable lean only, raw
lamb, new zealand, imported, loin saddle, separable lean and fat, cooked, fast roasted
lamb, new zealand, imported, loin saddle, separable lean and fat, raw
lamb, new zealand, imported, loin saddle, separable lean only, cooked, fast roasted
lamb, new zealand, imported, loin saddle, separable lean only, raw
lamb, new zealand, imported, loin, boneless, separable lean and fat, cooked, fast roasted
lamb, new zealand, imported, loin, boneless, separable lean and fat, raw
lamb, new zealand, imported, loin, boneless, separable lean only, cooked, fast roasted
lamb, new zealand, imported, loin, boneless, separable lean only, raw
lamb, new zealand, imported, neck chops, separable lean and fat, cooked, braised
lamb, new zealand, imported, neck chops, separable lean and fat, raw
lamb, new zealand, imported, neck chops, separable lean only, cooked, braised
lamb, new zealand, imported, neck chops, separable lean only, raw
lamb, new zealand, imported, netted shoulder, rolled, boneless, separable lean and fat, cooked, slow roasted
lamb, new zealand, imported, netted shoulder, rolled, boneless, separable lean and fat, raw
lamb, new zealand, imported, netted shoulder, rolled, boneless, separable lean only, cooked, slow roasted
lamb, new zealand, imported, netted shoulder, rolled, boneless, separable lean only, raw
lamb, new zealand, imported, rack - fully frenched, separable lean and fat, cooked, fast roasted
lamb, new zealand, imported, rack - fully frenched, separable lean and fat, raw
lamb, new zealand, imported, rack - fully frenched, separable lean only, cooked, fast roasted
lamb, new zealand, imported, rack - fully frenched, separable lean only, raw
lamb, new zealand, imported, rack - partly frenched, separable lean and fat, cooked, fast roasted
lamb, new zealand, imported, rack - partly frenched, separable lean and fat, raw
lamb, new zealand, imported, rack - partly frenched, separable lean only, cooked, fast roasted
lamb, new zealand, imported, rack - partly frenched, separable lean only, raw
lamb, new zealand, imported, square-cut shoulder chops, separable lean and fat, cooked, braised
lamb, new zealand, imported, square-cut shoulder chops, separable lean and fat, raw
lamb, new zealand, imported, square-cut shoulder chops, separable lean only, cooked, braised
lamb, new zealand, imported, square-cut shoulder chops, separable lean only, raw
lamb, new zealand, imported, square-cut shoulder, separable lean and fat, cooked, slow roasted
lamb, new zealand, imported, square-cut shoulder, separable lean and fat, raw
lamb, new zealand, imported, square-cut shoulder, separable lean only, cooked, slow roasted
lamb, new zealand, imported, square-cut shoulder, separable lean only, raw
lamb, new zealand, imported, subcutaneous fat, cooked
lamb, new zealand, imported, subcutaneous fat, raw
lamb, new zealand, imported, sweetbread, cooked, soaked and simmered
lamb, new zealand, imported, sweetbread, raw
lamb, new zealand, imported, tenderloin, separable lean and fat, cooked, fast fried
lamb, new zealand, imported, tenderloin, separable lean and fat, raw
lamb, new zealand, imported, tenderloin, separable lean only, cooked, fast fried
lamb, new zealand, imported, tenderloin, separable lean only, raw
lamb, new zealand, imported, testes, cooked, soaked and fried
lamb, new zealand, imported, testes, raw
lamb, new zealand, imported, tongue - swiss cut, cooked, soaked and simmered
lamb, new zealand, imported, tongue - swiss cut, raw
lamb, new zealand, imported, tunnel-boned leg, chump off, shank off, separable lean and fat, cooked, slow roasted
lamb, new zealand, imported, tunnel-boned leg, chump off, shank off, separable lean and fat, raw
lamb, new zealand, imported, tunnel-boned leg, chump off, shank off, separable lean only, cooked, slow roasted
lamb, new zealand, imported, tunnel-boned leg, chump off, shank off, separable lean only, raw
lamb, variety meats and by-products, brain, cooked, braised
lamb, variety meats and by-products, brain, cooked, pan-fried
lamb, variety meats and by-products, brain, raw
lamb, variety meats and by-products, heart, cooked, braised
lamb, variety meats and by-products, heart, raw
lamb, variety meats and by-products, kidneys, cooked, braised
lamb, variety meats and by-products, kidneys, raw
lamb, variety meats and by-products, liver, cooked, braised
lamb, variety meats and by-products, liver, cooked, pan-fried
lamb, variety meats and by-products, liver, raw
lamb, variety meats and by-products, lungs, cooked, braised
lamb, variety meats and by-products, lungs, raw
lamb, variety meats and by-products, mechanically separated, raw
lamb, variety meats and by-products, pancreas, cooked, braised
lamb, variety meats and by-products, pancreas, raw
lamb, variety meats and by-products, spleen, cooked, braised
lamb, variety meats and by-products, spleen, raw
lamb, variety meats and by-products, tongue, cooked, braised
lamb, variety meats and by-products, tongue, raw
lambsquarters, cooked, boiled, drained, with salt
lambsquarters, cooked, boiled, drained, without salt
lambsquarters, raw
lambsquarters, raw (northern plains indians)
lambsquarters, steamed (northern plains indians)
lard
lasagna with meat & sauce, frozen entree
lasagna with meat & sauce, low-fat, frozen entree
lasagna with meat sauce, frozen, prepared
lasagna, cheese, frozen, prepared
lasagna, cheese, frozen, unprepared
lasagna, vegetable, frozen, baked
lean pockets, ham n cheddar
lean pockets, meatballs & mozzarella
leavening agents, baking powder, double-acting, sodium aluminum sulfate
leavening agents, baking powder, double-acting, straight phosphate
leavening agents, baking powder, low-sodium
leavening agents, baking soda
leavening agents, cream of tartar
leavening agents, yeast, baker's, active dry
leavening agents, yeast, baker's, compressed
lebanon bologna, beef
leeks, (bulb and lower leaf-portion), cooked, boiled, drained, with salt
leeks, (bulb and lower leaf-portion), cooked, boiled, drained, without salt
leeks, (bulb and lower leaf-portion), raw
leeks, (bulb and lower-leaf portion), freeze-dried
lemon grass (citronella), raw
lemon juice from concentrate, bottled, concord
lemon juice from concentrate, bottled, real lemon
lemon juice from concentrate, canned or bottled
lemon juice, frozen, unsweetened, single strength
lemon juice, raw
lemon peel, raw
lemonade, frozen concentrate, pink
lemonade, frozen concentrate, white
lemonade, frozen concentrate, white, prepared with water
lemonade, powder, prepared with water
lemons, raw, without peel
lentils, mature seeds, cooked, boiled, with salt
lentils, mature seeds, cooked, boiled, without salt
lentils, pink or red, raw
lentils, raw
lentils, sprouted, cooked, stir-fried, with salt
lentils, sprouted, cooked, stir-fried, without salt
lentils, sprouted, raw
lettuce, butterhead (includes boston and bibb types), raw
lettuce, cos or romaine, raw
lettuce, green leaf, raw
lettuce, iceberg (includes crisphead types), raw
lettuce, red leaf, raw
light ice cream, creamsicle
light ice cream, soft serve, blended with cookie pieces
light ice cream, soft serve, blended with milk chocolate candies
lima beans, immature seeds, canned, no salt added, solids and liquids
lima beans, immature seeds, canned, regular pack, solids and liquids
lima beans, immature seeds, cooked, boiled, drained, with salt
lima beans, immature seeds, cooked, boiled, drained, without salt
lima beans, immature seeds, frozen, baby, cooked, boiled, drained, with salt
lima beans, immature seeds, frozen, baby, cooked, boiled, drained, without salt
lima beans, immature seeds, frozen, baby, unprepared
lima beans, immature seeds, frozen, fordhook, cooked, boiled, drained, with salt
lima beans, immature seeds, frozen, fordhook, cooked, boiled, drained, without salt
lima beans, immature seeds, frozen, fordhook, unprepared
lima beans, immature seeds, raw
lima beans, large, mature seeds, canned
lima beans, large, mature seeds, cooked, boiled, with salt
lima beans, large, mature seeds, cooked, boiled, without salt
lima beans, large, mature seeds, raw
lima beans, thin seeded (baby), mature seeds, cooked, boiled, with salt
lima beans, thin seeded (baby), mature seeds, cooked, boiled, without salt
lima beans, thin seeded (baby), mature seeds, raw
lime juice, canned or bottled, unsweetened
lime juice, raw
limeade, frozen concentrate, prepared with water
limes, raw
litchis, dried
litchis, raw
little caesars 14" cheese pizza, large deep dish crust
little caesars 14" cheese pizza, thin crust
little caesars 14" original round cheese pizza, regular crust
little caesars 14" original round meat and vegetable pizza, regular crust
little caesars 14" original round pepperoni pizza, regular crust
little caesars 14" pepperoni pizza, large deep dish crust
liver cheese, pork
liver sausage, liverwurst, pork
liverwurst spread
loganberries, frozen
loma linda big franks, canned, unprepared
loma linda linketts, canned, unprepared
loma linda little links, canned, unprepared
loma linda low fat big franks, canned, unprepared
loma linda redi-burger, canned, unprepared
loma linda swiss stake with gravy, canned, unprepared
loma linda tender bits, canned, unprepared
loma linda tender rounds with gravy, canned, unprepared
loma linda vege-burger, canned, unprepared
longans, dried
longans, raw
loquats, raw
lotus root, cooked, boiled, drained, with salt
lotus root, cooked, boiled, drained, without salt
lotus root, raw
luncheon meat, pork and chicken, minced, canned, includes spam lite
luncheon meat, pork with ham, minced, canned, includes spam (hormel)
luncheon meat, pork, canned
luncheon meat, pork, ham, and chicken, minced, canned, reduced sodium, added ascorbic acid, includes spam, 25% less sodium
luncheon sausage, pork and beef
luncheon slices, meatless
lupins, mature seeds, cooked, boiled, with salt
lupins, mature seeds, cooked, boiled, without salt
lupins, mature seeds, raw
luxury loaf, pork
macaroni and cheese dinner with dry sauce mix, boxed, uncooked
macaroni and cheese loaf, chicken, pork and beef
macaroni and cheese, box mix with cheese sauce, prepared
macaroni and cheese, box mix with cheese sauce, unprepared
macaroni and cheese, canned entree
macaroni and cheese, canned, microwavable
macaroni and cheese, dry mix, prepared with 2% milk and 80% stick margarine from dry mix
macaroni and cheese, frozen entree
macaroni or noodles with cheese, made from reduced fat packaged mix, unprepared
macaroni or noodles with cheese, microwaveable, unprepared
macaroni, vegetable, enriched, cooked
macaroni, vegetable, enriched, dry
malabar spinach, cooked
malt beverage, includes non-alcoholic beer
mammy-apple, (mamey), raw
mango nectar, canned
mango, dried, sweetened
mangos, raw
mangosteen, canned, syrup pack
maraschino cherries, canned, drained
margarine spread, approximately 48% fat, tub
margarine, 80% fat, stick, includes regular and hydrogenated corn and soybean oils
margarine, 80% fat, tub, canola harvest soft spread (canola, palm and palm kernel oils)
margarine, industrial, non-dairy, cottonseed, soy oil (partially hydrogenated ), for flaky pastries
margarine, industrial, soy and partially hydrogenated soy oil, use for baking, sauces and candy
margarine, margarine-like vegetable oil spread, 67-70% fat, tub
margarine, margarine-type vegetable oil spread, 70% fat, soybean and partially hydrogenated soybean, stick
margarine, regular, 80% fat, composite, stick, with salt
margarine, regular, 80% fat, composite, stick, with salt, with added vitamin d
margarine, regular, 80% fat, composite, stick, without salt
margarine, regular, 80% fat, composite, stick, without salt, with added vitamin d
margarine, regular, 80% fat, composite, tub, with salt
margarine, regular, 80% fat, composite, tub, with salt, with added vitamin d
margarine, regular, 80% fat, composite, tub, without salt
margarine, regular, hard, soybean (hydrogenated)
margarine-like shortening, industrial, soy (partially hydrogenated), cottonseed, and soy, principal use flaky pastries
margarine-like spread with yogurt, 70% fat, stick, with salt
margarine-like spread with yogurt, approximately 40% fat, tub, with salt
margarine-like spread, benecol light spread
margarine-like spread, smart balance light buttery spread
margarine-like spread, smart balance omega plus spread (with plant sterols & fish oil)
margarine-like spread, smart balance regular buttery spread with flax oil
margarine-like spread, smart beat smart squeeze
margarine-like spread, smart beat super light without saturated fat
margarine-like vegetable-oil spread, stick/tub/bottle, 60% fat, with added vitamin d
margarine-like, butter-margarine blend, 80% fat, stick, without salt
margarine-like, margarine-butter blend, soybean oil and butter
margarine-like, vegetable oil spread, 20% fat, with salt
margarine-like, vegetable oil spread, 20% fat, without salt
margarine-like, vegetable oil spread, 60% fat, stick, with salt
margarine-like, vegetable oil spread, 60% fat, stick, with salt, with added vitamin d
margarine-like, vegetable oil spread, 60% fat, stick/tub/bottle, with salt
margarine-like, vegetable oil spread, 60% fat, stick/tub/bottle, without salt
margarine-like, vegetable oil spread, 60% fat, stick/tub/bottle, without salt, with added vitamin d
margarine-like, vegetable oil spread, 60% fat, tub, with salt
margarine-like, vegetable oil spread, 60% fat, tub, with salt, with added vitamin d
margarine-like, vegetable oil spread, approximately 37% fat, unspecified oils, with salt, with added vitamin d
margarine-like, vegetable oil spread, fat free, liquid, with salt
margarine-like, vegetable oil spread, fat-free, tub
margarine-like, vegetable oil spread, stick or tub, sweetened
margarine-like, vegetable oil spread, unspecified oils, approximately 37% fat, with salt
margarine-like, vegetable oil-butter spread, reduced calorie, tub, with salt
margarine-like, vegetable oil-butter spread, tub, with salt
marmalade, orange
martha white foods, martha white's buttermilk biscuit mix, dry
martha white foods, martha white's chewy fudge brownie mix, dry
mary's gone crackers, original crackers, organic gluten free
mashu roots, raw (alaska native)
mayonnaise dressing, no cholesterol
mayonnaise, low sodium, low calorie or diet
mayonnaise, made with tofu
mayonnaise, reduced fat, with olive oil
mayonnaise, reduced-calorie or diet, cholesterol-free
mcdonald's bacon ranch salad with crispy chicken
mcdonald's, bacon egg & cheese biscuit
mcdonald's, bacon ranch salad with grilled chicken
mcdonald's, bacon ranch salad without chicken
mcdonald's, bacon, egg & cheese mcgriddles
mcdonald's, baked apple pie
mcdonald's, barbeque sauce
mcdonald's, big breakfast
mcdonald's, big mac
mcdonald's, big mac (without big mac sauce)
mcdonald's, cheeseburger
mcdonald's, chicken mcnuggets
mcdonald's, creamy ranch sauce
mcdonald's, deluxe breakfast, with syrup and margarine
mcdonald's, double cheeseburger
mcdonald's, double quarter pounder with cheese
mcdonald's, egg mcmuffin
mcdonald's, filet-o-fish
mcdonald's, filet-o-fish (without tartar sauce)
mcdonald's, french fries
mcdonald's, fruit 'n yogurt parfait
mcdonald's, fruit 'n yogurt parfait (without granola)
mcdonald's, hamburger
mcdonald's, hash brown
mcdonald's, hot caramel sundae
mcdonald's, hot fudge sundae
mcdonald's, hot mustard sauce
mcdonald's, hotcakes (plain)
mcdonald's, hotcakes (with 2 pats margarine & syrup)
mcdonald's, hotcakes and sausage
mcdonald's, low fat caramel sauce
mcdonald's, mcchicken sandwich
mcdonald's, mcchicken sandwich (without mayonnaise)
mcdonald's, mcflurry with m&m's candies
mcdonald's, mcflurry with oreo cookies
mcdonald's, newman's own cobb dressing
mcdonald's, newman's own creamy caesar dressing
mcdonald's, newman's own low fat balsamic vinaigrette
mcdonald's, newman's own ranch dressing
mcdonald's, peanuts (for sundaes)
mcdonald's, premium crispy chicken classic sandwich
mcdonald's, premium crispy chicken club sandwich
mcdonald's, premium crispy chicken ranch blt sandwich
mcdonald's, premium grilled chicken classic sandwich
mcdonald's, premium grilled chicken club sandwich
mcdonald's, premium grilled chicken ranch blt sandwich
mcdonald's, quarter pounder
mcdonald's, quarter pounder with cheese
mcdonald's, ranch snack wrap, crispy
mcdonald's, ranch snack wrap, grilled
mcdonald's, sausage biscuit
mcdonald's, sausage biscuit with egg
mcdonald's, sausage burrito
mcdonald's, sausage mcgriddles
mcdonald's, sausage mcmuffin
mcdonald's, sausage mcmuffin with egg
mcdonald's, sausage, egg & cheese mcgriddles
mcdonald's, side salad
mcdonald's, southern style chicken biscuit
mcdonald's, spicy buffalo sauce
mcdonald's, strawberry sundae
mcdonald's, sweet 'n sour sauce
mcdonald's, tangy honey mustard sauce
mcdonald's, vanilla reduced fat ice cream cone
mckee baking, little debbie nutty bars, wafers with peanut butter, chocolate covered
meat drippings (lard, beef tallow, mutton tallow)
meat extender
meatballs, frozen, italian style
meatballs, meatless
melon balls, frozen
melon, banana (navajo)
melons, cantaloupe, raw
melons, casaba, raw
melons, honeydew, raw
milk and cereal bar
milk dessert bar, frozen, made from lowfat milk
milk dessert, frozen, milk-fat free, chocolate
milk shakes, thick chocolate
milk shakes, thick vanilla
milk substitutes, fluid, with lauric acid oil
milk, buttermilk, dried
milk, buttermilk, fluid, cultured, lowfat
milk, buttermilk, fluid, cultured, reduced fat
milk, buttermilk, fluid, whole
milk, canned, condensed, sweetened
milk, canned, evaporated, nonfat, with added vitamin a and vitamin d
milk, canned, evaporated, with added vitamin a
milk, canned, evaporated, with added vitamin d and without added vitamin a
milk, canned, evaporated, without added vitamin a and vitamin d
milk, chocolate beverage, hot cocoa, homemade
milk, chocolate, fat free, with added vitamin a and vitamin d
milk, chocolate, fluid, commercial, reduced fat, with added calcium
milk, chocolate, fluid, commercial, reduced fat, with added vitamin a and vitamin d
milk, chocolate, fluid, commercial, whole, with added vitamin a and vitamin d
milk, chocolate, lowfat, reduced sugar
milk, chocolate, lowfat, with added vitamin a and vitamin d
milk, dry, nonfat, calcium reduced
milk, dry, nonfat, instant, with added vitamin a and vitamin d
milk, dry, nonfat, instant, without added vitamin a and vitamin d
milk, dry, nonfat, regular, with added vitamin a and vitamin d
milk, dry, nonfat, regular, without added vitamin a and vitamin d
milk, dry, whole, with added vitamin d
milk, dry, whole, without added vitamin d
milk, evaporated, 2% fat, with added vitamin a and vitamin d
milk, filled, fluid, with blend of hydrogenated vegetable oils
milk, filled, fluid, with lauric acid oil
milk, fluid, 1% fat, without added vitamin a and vitamin d
milk, fluid, nonfat, calcium fortified (fat free or skim)
milk, goat, fluid, with added vitamin d
milk, human, mature, fluid
milk, imitation, non-soy
milk, indian buffalo, fluid
milk, low sodium, fluid
milk, lowfat, fluid, 1% milkfat, protein fortified, with added vitamin a and vitamin d
milk, lowfat, fluid, 1% milkfat, with added nonfat milk solids, vitamin a and vitamin d
milk, lowfat, fluid, 1% milkfat, with added vitamin a and vitamin d
milk, nonfat, fluid, protein fortified, with added vitamin a and vitamin d (fat free and skim)
milk, nonfat, fluid, with added nonfat milk solids, vitamin a and vitamin d (fat free or skim)
milk, nonfat, fluid, with added vitamin a and vitamin d (fat free or skim)
milk, nonfat, fluid, without added vitamin a and vitamin d (fat free or skim)
milk, producer, fluid, 3.7% milkfat
milk, reduced fat, fluid, 2% milkfat, protein fortified, with added vitamin a and vitamin d
milk, reduced fat, fluid, 2% milkfat, with added nonfat milk solids and vitamin a and vitamin d
milk, reduced fat, fluid, 2% milkfat, with added nonfat milk solids, without added vitamin a
milk, reduced fat, fluid, 2% milkfat, with added vitamin a and vitamin d
milk, reduced fat, fluid, 2% milkfat, without added vitamin a and vitamin d
milk, sheep, fluid
milk, whole, 3.25% milkfat, with added vitamin d
milk, whole, 3.25% milkfat, without added vitamin a and vitamin d
millet flour
millet, cooked
millet, puffed
millet, raw
miso
mission foods, mission flour tortillas, soft taco, 8 inch
molasses
mollusks, abalone, mixed species, cooked, fried
mollusks, abalone, mixed species, raw
mollusks, clam, mixed species, canned, drained solids
mollusks, clam, mixed species, canned, liquid
mollusks, clam, mixed species, cooked, breaded and fried
mollusks, clam, mixed species, cooked, moist heat
mollusks, clam, mixed species, raw
mollusks, conch, baked or broiled
mollusks, cuttlefish, mixed species, cooked, moist heat
mollusks, cuttlefish, mixed species, raw
mollusks, mussel, blue, cooked, moist heat
mollusks, mussel, blue, raw
mollusks, octopus, common, cooked, moist heat
mollusks, octopus, common, raw
mollusks, oyster, eastern, canned
mollusks, oyster, eastern, cooked, breaded and fried
mollusks, oyster, eastern, farmed, cooked, dry heat
mollusks, oyster, eastern, farmed, raw
mollusks, oyster, eastern, wild, cooked, dry heat
mollusks, oyster, eastern, wild, cooked, moist heat
mollusks, oyster, eastern, wild, raw
mollusks, oyster, pacific, cooked, moist heat
mollusks, oyster, pacific, raw
mollusks, scallop, (bay and sea), cooked, steamed
mollusks, scallop, mixed species, cooked, breaded and fried
mollusks, scallop, mixed species, imitation, made from surimi
mollusks, scallop, mixed species, raw
mollusks, snail, raw
mollusks, squid, mixed species, cooked, fried
mollusks, squid, mixed species, raw
mollusks, whelk, unspecified, cooked, moist heat
mollusks, whelk, unspecified, raw
moose, liver, braised (alaska native)
moose, meat, raw (alaska native)
mori-nu, tofu, silken, extra firm
mori-nu, tofu, silken, firm
mori-nu, tofu, silken, lite extra firm
mori-nu, tofu, silken, lite firm
mori-nu, tofu, silken, soft
morningstar farms asian veggie patties, frozen, unprepared
morningstar farms bbq riblets, frozen, unprepared
morningstar farms breakfast bacon strips, frozen, unprepared
morningstar farms breakfast biscuit sausage, egg & cheese, frozen, unprepared
morningstar farms breakfast pattie with organic soy, frozen, unprepared
morningstar farms breakfast pattie, frozen, unprepared
morningstar farms breakfast sandwich veggie sausage egg & cheese english muffin, frozen, unprepared
morningstar farms breakfast sandwich veggie scramble & cheese english muffin, frozen, unprepared
morningstar farms breakfast sausage links, frozen, unprepared
morningstar farms breakfast sausage patties maple flavored, frozen, unprepared
morningstar farms breakfast sausage patties, frozen, unprepared
morningstar farms buffalo chik patties, frozen, unprepared
morningstar farms buffalo wings, frozen, unprepared
morningstar farms california turk'y burger, frozen, unprepared
morningstar farms chik patties original, frozen, unprepared
morningstar farms chik patties, frozen, unprepared
morningstar farms chik'n grill veggie patties, frozen, unprepared
morningstar farms chik'n nuggets, frozen, unprepared
morningstar farms chipotle black bean crumbles, frozen, unprepared
morningstar farms corn dog mini, frozen, unprepared
morningstar farms corn dog, frozen, unprepared
morningstar farms garden veggie nuggets, frozen, unprepared
morningstar farms garden veggie patties, frozen, unprepared
morningstar farms grillers burger style recipe crumbles, frozen, unprepared
morningstar farms grillers chik'n veggie patties, frozen, unprepared
morningstar farms grillers original, frozen, unprepared
morningstar farms grillers prime, frozen, unprepared
morningstar farms grillers quarter pound veggie burger, frozen, unprepared
morningstar farms grillers vegan, frozen, unprepared
morningstar farms hot and spicy veggie sausage patties, frozen, unprepared
morningstar farms italian herb chik'n pattie, frozen, unprepared
morningstar farms lasagna with veggie sausage, frozen, unprepared
morningstar farms meal starters veggie meatballs, frozen, unprepared
morningstar farms mediterranean chickpea, frozen, unprepared
morningstar farms mushroom lover's burger, frozen, unprepared
morningstar farms parmesan garlic wings, frozen, unprepared
morningstar farms pizza, baja black bean, single serve, frozen, unprepared
morningstar farms roasted garlic & quinoa burger, frozen, unprepared
morningstar farms sausage style recipe crumbles, frozen, unprepared
morningstar farms sesame chik'n entree, frozen, unprepared
morningstar farms spicy black bean burger, frozen, unprepared
morningstar farms spicy black bean enchilada entree, frozen, unprepared
morningstar farms spicy indian veggie burger, frozen, unprepared
morningstar farms tomato & basil pizza burger, frozen, unprepared
morningstar farms tuscan greens & beans, frozen, unprepared
morningstar farms veggie dog, frozen, unprepared
mortadella, beef, pork
mothbeans, mature seeds, cooked, boiled, with salt
mothbeans, mature seeds, cooked, boiled, without salt
mothbeans, mature seeds, raw
mother's loaf, pork
mother's, 4th of july circus animal cookies
mother's, chocolate chip cookies
mother's, circus animal cookies
mother's, coconut cocadas cookies
mother's, double fudge creme sandwich cookies
mother's, english tea sandwich cookies
mother's, halloween circus animals cookies
mother's, holiday circus animal cookies
mother's, iced lemonade cookies
mother's, iced oatmeal cookies
mother's, jungle animal cookies
mother's, macaroon cookies
mother's, old fashioned chocolate chip cookies
mother's, old fashioned iced oatmeal cookies
mother's, old fashioned oatmeal cookies
mother's, peanut butter gauchos cookies
mother's, taffy sandwich cookies
mother's, vanilla sandwich cookies
mountain yam, hawaii, cooked, steamed, with salt
mountain yam, hawaii, cooked, steamed, without salt
mountain yam, hawaii, raw
mouse nuts, roots (alaska native)
mouse nuts, seedlings (alaska native)
muffin, blueberry, commercially prepared, low-fat
muffins, blueberry, commercially prepared (includes mini-muffins)
muffins, blueberry, dry mix
muffins, blueberry, prepared from recipe, made with low fat (2%) milk
muffins, blueberry, toaster-type
muffins, blueberry, toaster-type, toasted
muffins, corn, commercially prepared
muffins, corn, dry mix, prepared
muffins, corn, prepared from recipe, made with low fat (2%) milk
muffins, corn, toaster-type
muffins, oat bran
muffins, plain, prepared from recipe, made with low fat (2%) milk
muffins, wheat bran, dry mix
muffins, wheat bran, toaster-type with raisins, toasted
mulberries, raw
mung beans, mature seeds, cooked, boiled, with salt
mung beans, mature seeds, cooked, boiled, without salt
mung beans, mature seeds, raw
mung beans, mature seeds, sprouted, cooked, boiled, drained, with salt
mung beans, mature seeds, sprouted, cooked, boiled, drained, without salt
mung beans, mature seeds, sprouted, cooked, stir-fried
mung beans, mature seeds, sprouted, raw
mungo beans, mature seeds, cooked, boiled, with salt
mungo beans, mature seeds, cooked, boiled, without salt
mungo beans, mature seeds, raw
murray, chocolate creme sandwich cookies
murray, chocolatey chip thins cookies
murray, cookie jar classics, butter cookies
murray, cookie jar classics, coconut bars cookies
murray, duplex creme sandwich cookies
murray, honey graham
murray, jacks vanilla wafers
murray, lemon creme sandwich cookies
murray, old fashioned gingersnaps cookies
murray, old fashioned iced oatmeal cookies
murray, southern kitchen, chocolate chip cookies
murray, southern kitchen, coconut cookies
murray, southern kitchen, iced oatmeal cookies
murray, southern kitchen, oatmeal cookies
murray, sugar free, chocolate chip & pecan cookies
murray, sugar free, chocolate chip cookies
murray, sugar free, chocolate creme sandwich cookies
murray, sugar free, fudge dipped grahams
murray, sugar free, fudge dipped mint cookies
murray, sugar free, fudge dipped wafers
murray, sugar free, lemon creme sandwich cookies
murray, sugar free, oatmeal cookies
murray, sugar free, peanut butter cookies
murray, sugar free, pecan shortbread cookies
murray, sugar free, shortbread bites
murray, sugar free, shortbread cookies
murray, sugar free, vanilla creme sandwich cookies
murray, sugar free, vanilla sugar wafer
murray, sugar free, vanilla wafer
murray, vanilla creme sandwich cookies
murray, vanilla sugar wafer
murray, vanilla wafer
mush, blue corn with ash (navajo)
mushroom, white, exposed to ultraviolet light, raw
mushrooms, brown, italian, or crimini, exposed to ultraviolet light, raw
mushrooms, brown, italian, or crimini, raw
mushrooms, canned, drained solids
mushrooms, chanterelle, raw
mushrooms, enoki, raw
mushrooms, maitake, raw
mushrooms, morel, raw
mushrooms, oyster, raw
mushrooms, portabella, exposed to ultraviolet light, grilled
mushrooms, portabella, exposed to ultraviolet light, raw
mushrooms, portabella, grilled
mushrooms, portabella, raw
mushrooms, shiitake, cooked, with salt
mushrooms, shiitake, cooked, without salt
mushrooms, shiitake, dried
mushrooms, shiitake, raw
mushrooms, shiitake, stir-fried
mushrooms, straw, canned, drained solids
mushrooms, white, cooked, boiled, drained, with salt
mushrooms, white, cooked, boiled, drained, without salt
mushrooms, white, microwaved
mushrooms, white, raw
mushrooms, white, stir-fried
mustard greens, cooked, boiled, drained, with salt
mustard greens, cooked, boiled, drained, without salt
mustard greens, frozen, cooked, boiled, drained, with salt
mustard greens, frozen, cooked, boiled, drained, without salt
mustard greens, frozen, unprepared
mustard greens, raw
mustard spinach, (tendergreen), cooked, boiled, drained, with salt
mustard spinach, (tendergreen), cooked, boiled, drained, without salt
mustard spinach, (tendergreen), raw
mustard, prepared, yellow
mutton, cooked, roasted (navajo)
nabisco, nabisco grahams crackers
nabisco, nabisco oreo crunchies, cookie crumb topping
nabisco, nabisco ritz crackers
nabisco, nabisco snackwell's fat free devil's food cookie cakes
nance, canned, syrup, drained
nance, frozen, unsweetened
naranjilla (lulo) pulp, frozen, unsweetened
natto
nectarines, raw
new england brand sausage, pork, beef
new zealand spinach, cooked, boiled, drained, with salt
new zealand spinach, cooked, boiled, drained, without salt
new zealand spinach, raw
noodles, chinese, cellophane or long rice (mung beans), dehydrated
noodles, chinese, chow mein
noodles, egg, cooked, enriched, with added salt
noodles, egg, cooked, unenriched, with added salt
noodles, egg, dry, enriched
noodles, egg, dry, unenriched
noodles, egg, enriched, cooked
noodles, egg, spinach, enriched, cooked
noodles, egg, spinach, enriched, dry
noodles, egg, unenriched, cooked, without added salt
noodles, flat, crunchy, chinese restaurant
noodles, japanese, soba, cooked
noodles, japanese, soba, dry
noodles, japanese, somen, cooked
noodles, japanese, somen, dry
nopales, cooked, without salt
nopales, raw
nutritional supplement for people with diabetes, liquid
nuts, acorn flour, full fat
nuts, acorns, dried
nuts, acorns, raw
nuts, almond butter, plain, with salt added
nuts, almond butter, plain, without salt added
nuts, almond paste
nuts, almonds
nuts, almonds, blanched
nuts, almonds, dry roasted, with salt added
nuts, almonds, dry roasted, without salt added
nuts, almonds, honey roasted, unblanched
nuts, almonds, oil roasted, lightly salted
nuts, almonds, oil roasted, with salt added
nuts, almonds, oil roasted, with salt added, smoke flavor
nuts, almonds, oil roasted, without salt added
nuts, beechnuts, dried
nuts, brazilnuts, dried, unblanched
nuts, butternuts, dried
nuts, cashew butter, plain, with salt added
nuts, cashew butter, plain, without salt added
nuts, cashew nuts, dry roasted, with salt added
nuts, cashew nuts, dry roasted, without salt added
nuts, cashew nuts, oil roasted, with salt added
nuts, cashew nuts, oil roasted, without salt added
nuts, cashew nuts, raw
nuts, chestnuts, chinese, boiled and steamed
nuts, chestnuts, chinese, dried
nuts, chestnuts, chinese, raw
nuts, chestnuts, chinese, roasted
nuts, chestnuts, european, boiled and steamed
nuts, chestnuts, european, dried, peeled
nuts, chestnuts, european, dried, unpeeled
nuts, chestnuts, european, raw, peeled
nuts, chestnuts, european, raw, unpeeled
nuts, chestnuts, european, roasted
nuts, chestnuts, japanese, boiled and steamed
nuts, chestnuts, japanese, dried
nuts, chestnuts, japanese, raw
nuts, chestnuts, japanese, roasted
nuts, coconut cream, canned, sweetened
nuts, coconut cream, raw (liquid expressed from grated meat)
nuts, coconut meat, dried (desiccated), creamed
nuts, coconut meat, dried (desiccated), not sweetened
nuts, coconut meat, dried (desiccated), sweetened, flaked, canned
nuts, coconut meat, dried (desiccated), sweetened, flaked, packaged
nuts, coconut meat, dried (desiccated), sweetened, shredded
nuts, coconut meat, dried (desiccated), toasted
nuts, coconut meat, raw
nuts, coconut milk, canned (liquid expressed from grated meat and water)
nuts, coconut milk, frozen (liquid expressed from grated meat and water)
nuts, coconut milk, raw (liquid expressed from grated meat and water)
nuts, coconut water (liquid from coconuts)
nuts, formulated, wheat-based, all flavors except macadamia, without salt
nuts, formulated, wheat-based, unflavored, with salt added
nuts, ginkgo nuts, canned
nuts, ginkgo nuts, dried
nuts, ginkgo nuts, raw
nuts, hazelnuts or filberts
nuts, hazelnuts or filberts, blanched
nuts, hazelnuts or filberts, dry roasted, without salt added
nuts, hickorynuts, dried
nuts, macadamia nuts, dry roasted, with salt added
nuts, macadamia nuts, dry roasted, without salt added
nuts, macadamia nuts, raw
nuts, mixed nuts, dry roasted, with peanuts, salt added, chosen roaster
nuts, mixed nuts, dry roasted, with peanuts, salt added, planters pistachio blend
nuts, mixed nuts, dry roasted, with peanuts, with salt added
nuts, mixed nuts, dry roasted, with peanuts, without salt added
nuts, mixed nuts, oil roasted, with peanuts, lightly salted
nuts, mixed nuts, oil roasted, with peanuts, with salt added
nuts, mixed nuts, oil roasted, with peanuts, without salt added
nuts, mixed nuts, oil roasted, without peanuts, lightly salted
nuts, mixed nuts, oil roasted, without peanuts, with salt added
nuts, mixed nuts, oil roasted, without peanuts, without salt added
nuts, pecans
nuts, pecans, dry roasted, with salt added
nuts, pecans, dry roasted, without salt added
nuts, pecans, oil roasted, with salt added
nuts, pecans, oil roasted, without salt added
nuts, pilinuts, dried
nuts, pine nuts, dried
nuts, pine nuts, pinyon, dried
nuts, pistachio nuts, dry roasted, with salt added
nuts, pistachio nuts, dry roasted, without salt added
nuts, pistachio nuts, raw
nuts, walnuts, black, dried
nuts, walnuts, dry roasted, with salt added
nuts, walnuts, english
nuts, walnuts, glazed
oat bran, cooked
oat bran, raw
oat flour, partially debranned
oats
octopus (alaska native)
oheloberries, raw
oil, almond
oil, apricot kernel
oil, avocado
oil, babassu
oil, bearded seal (oogruk) (alaska native)
oil, beluga, whale (alaska native)
oil, canola
oil, cocoa butter
oil, coconut
oil, cooking and salad, enova, 80% diglycerides
oil, corn and canola
oil, corn, industrial and retail, all purpose salad or cooking
oil, corn, peanut, and olive
oil, cottonseed, salad or cooking
oil, cupu assu
oil, flaxseed, cold pressed
oil, flaxseed, contains added sliced flaxseed
oil, grapeseed
oil, hazelnut
oil, industrial, canola (partially hydrogenated) oil for deep fat frying
oil, industrial, canola for salads, woks and light frying
oil, industrial, canola with antifoaming agent, principal uses salads, woks and light frying
oil, industrial, canola, high oleic
oil, industrial, coconut (hydrogenated), used for whipped toppings and coffee whiteners
oil, industrial, coconut, confection fat, typical basis for ice cream coatings
oil, industrial, coconut, principal uses candy coatings, oil sprays, roasting nuts
oil, industrial, cottonseed, fully hydrogenated
oil, industrial, mid-oleic, sunflower
oil, industrial, palm and palm kernel, filling fat (non-hydrogenated)
oil, industrial, palm kernel (hydrogenated) , used for whipped toppings, non-dairy
oil, industrial, palm kernel (hydrogenated), confection fat, intermediate grade product
oil, industrial, palm kernel (hydrogenated), confection fat, uses similar to 95 degree hard butter
oil, industrial, palm kernel (hydrogenated), filling fat
oil, industrial, palm kernel, confection fat, uses similar to high quality cocoa butter
oil, industrial, soy ( partially hydrogenated), all purpose
oil, industrial, soy (partially hydrogenated ) and soy (winterized), pourable clear fry
oil, industrial, soy (partially hydrogenated ), palm, principal uses icings and fillings
oil, industrial, soy (partially hydrogenated)  and cottonseed, principal use as a tortilla shortening
oil, industrial, soy (partially hydrogenated), multiuse for non-dairy butter flavor
oil, industrial, soy (partially hydrogenated), principal uses popcorn and flavoring vegetables
oil, industrial, soy, fully hydrogenated
oil, industrial, soy, low linolenic
oil, industrial, soy, refined, for woks and light frying
oil, industrial, soy, ultra low linolenic
oil, mustard
oil, nutmeg butter
oil, oat
oil, olive, salad or cooking
oil, palm
oil, pam cooking spray, original
oil, peanut, salad or cooking
oil, poppyseed
oil, rice bran
oil, safflower, salad or cooking, high oleic (primary safflower oil of commerce)
oil, safflower, salad or cooking, linoleic, (over 70%)
oil, sesame, salad or cooking
oil, sheanut
oil, soybean lecithin
oil, soybean, salad or cooking
oil, soybean, salad or cooking, (partially hydrogenated)
oil, soybean, salad or cooking, (partially hydrogenated) and cottonseed
oil, spotted seal (alaska native)
oil, sunflower, high oleic (70% and over)
oil, sunflower, linoleic (less than 60%)
oil, sunflower, linoleic, (approx. 65%)
oil, sunflower, linoleic, (partially hydrogenated)
oil, teaseed
oil, tomatoseed
oil, ucuhuba butter
oil, vegetable, natreon canola, high stability, non trans, high oleic (70%)
oil, walnut
oil, walrus (alaska native)
oil, whale, bowhead (alaska native)
oil, wheat germ
okara
okra, cooked, boiled, drained, with salt
okra, cooked, boiled, drained, without salt
okra, frozen, cooked, boiled, drained, with salt
okra, frozen, cooked, boiled, drained, without salt
okra, frozen, unprepared
okra, raw
olive garden, cheese ravioli with marinara sauce
olive garden, chicken parmigiana without pasta
olive garden, lasagna classico
olive garden, spaghetti with meat sauce
olive garden, spaghetti with pomodoro sauce
olive loaf, pork
olives, pickled, canned or bottled, green
olives, ripe, canned (jumbo-super colossal)
olives, ripe, canned (small-extra large)
on the border, cheese enchilada
on the border, cheese quesadilla
on the border, mexican rice
on the border, refried beans
on the border, soft taco with ground beef, cheese and lettuce
onion rings, breaded, par fried, frozen, prepared, heated in oven
onion rings, breaded, par fried, frozen, unprepared
onions, canned, solids and liquids
onions, cooked, boiled, drained, with salt
onions, cooked, boiled, drained, without salt
onions, dehydrated flakes
onions, frozen, chopped, cooked, boiled, drained, with salt
onions, frozen, chopped, cooked, boiled, drained, without salt
onions, frozen, chopped, unprepared
onions, frozen, whole, cooked, boiled, drained, with salt
onions, frozen, whole, cooked, boiled, drained, without salt
onions, frozen, whole, unprepared
onions, raw
onions, spring or scallions (includes tops and bulb), raw
onions, sweet, raw
onions, welsh, raw
onions, yellow, sauteed
onions, young green, tops only
oopah (tunicate), whole animal (alaska native)
orange juice, canned, unsweetened
orange juice, chilled, includes from concentrate
orange juice, chilled, includes from concentrate, with added calcium
orange juice, chilled, includes from concentrate, with added calcium and vitamin d
orange juice, chilled, includes from concentrate, with added calcium and vitamins a, d, e
orange juice, frozen concentrate, unsweetened, diluted with 3 volume water
orange juice, frozen concentrate, unsweetened, diluted with 3 volume water, with added calcium
orange juice, frozen concentrate, unsweetened, undiluted
orange juice, frozen concentrate, unsweetened, undiluted, with added calcium
orange juice, raw
orange peel, raw
orange pineapple juice blend
orange-grapefruit juice, canned or bottled, unsweetened
oranges, raw, all commercial varieties
oranges, raw, california, valencias
oranges, raw, florida
oranges, raw, navels
oranges, raw, with peel
oscar mayer, bologna (beef)
oscar mayer, braunschweiger liver sausage (sliced)
oscar mayer, chicken breast (honey glazed)
oscar mayer, ham (chopped with natural juice)
oscar mayer, salami (hard)
oscar mayer, smokies sausage little cheese (pork, turkey)
oscar mayer, wieners (beef franks)
ostrich, fan, raw
ostrich, ground, cooked, pan-broiled
ostrich, ground, raw
ostrich, inside leg, cooked
ostrich, inside leg, raw
ostrich, inside strip, cooked
ostrich, inside strip, raw
ostrich, outside leg, raw
ostrich, outside strip, cooked
ostrich, outside strip, raw
ostrich, oyster, cooked
ostrich, oyster, raw
ostrich, round, raw
ostrich, tenderloin, raw
ostrich, tip trimmed, cooked
ostrich, tip trimmed, raw
ostrich, top loin, cooked
ostrich, top loin, raw
oven-roasted chicken breast roll
owl, horned, flesh, raw (alaska native)
p rego pasta, roasted garlic and herb italian sauce, ready-to-serve
pace, chipotle chunky salsa
pace, cilantro chunky salsa
pace, diced green chilies
pace, dry taco seasoning mix
pace, enchilada sauce
pace, green taco sauce
pace, jalapenos nacho sliced peppers
pace, lime & garlic chunky salsa
pace, organic picante sauce
pace, picante sauce
pace, pico de gallo
pace, red taco sauce
pace, salsa refried beans
pace, salsa verde
pace, spicy jalapeno refried beans
pace, tequila lime salsa
pace, thick & chunky salsa
pace, traditional refried beans
pace, triple pepper salsa
pan dulce, la ricura, salpora de arroz con azucar, cookie-like, contains wheat flour and rice flour
pancakes plain, frozen, ready-to-heat (includes buttermilk)
pancakes, blueberry, prepared from recipe
pancakes, buckwheat, dry mix, incomplete
pancakes, buttermilk, prepared from recipe
pancakes, gluten-free, frozen, ready-to-heat
pancakes, plain, dry mix, complete (includes buttermilk)
pancakes, plain, dry mix, complete, prepared
pancakes, plain, dry mix, incomplete (includes buttermilk)
pancakes, plain, dry mix, incomplete, prepared
pancakes, plain, frozen, ready-to-heat, microwave (includes buttermilk)
pancakes, plain, low fat, dry mix, incomplete (includes buttermilk)
pancakes, plain, prepared from recipe
pancakes, plain, reduced fat
pancakes, special dietary, dry mix
pancakes, whole wheat, dry mix, incomplete
pancakes, whole-wheat, dry mix, incomplete
pancakes, whole-wheat, dry mix, incomplete, prepared
papa john's 14" cheese pizza, original crust
papa john's 14" cheese pizza, thin crust
papa john's 14" pepperoni pizza, original crust
papa john's 14" the works pizza, original crust
papad
papaya nectar, canned
papaya, canned, heavy syrup, drained
papayas, raw
parmesan cheese topping, fat free
parsley, freeze-dried
parsley, fresh
parsnips, cooked, boiled, drained, with salt
parsnips, cooked, boiled, drained, without salt
parsnips, raw
passion-fruit juice, purple, raw
passion-fruit juice, yellow, raw
passion-fruit, (granadilla), purple, raw
pasta mix, classic beef, unprepared
pasta mix, classic cheeseburger macaroni, unprepared
pasta mix, italian four cheese lasagna, unprepared
pasta mix, italian lasagna, unprepared
pasta with sliced franks in tomato sauce, canned entree
pasta with tomato sauce, no meat, canned
pasta, cooked, enriched, with added salt
pasta, cooked, enriched, without added salt
pasta, cooked, unenriched, with added salt
pasta, cooked, unenriched, without added salt
pasta, dry, enriched
pasta, dry, unenriched
pasta, fresh-refrigerated, plain, as purchased
pasta, fresh-refrigerated, plain, cooked
pasta, fresh-refrigerated, spinach, as purchased
pasta, fresh-refrigerated, spinach, cooked
pasta, gluten-free, brown rice flour, cooked, tinkyada
pasta, gluten-free, corn and rice flour, cooked
pasta, gluten-free, corn flour and quinoa flour, cooked, ancient harvest
pasta, gluten-free, corn, cooked
pasta, gluten-free, corn, dry
pasta, gluten-free, rice flour and rice bran extract, cooked, de boles
pasta, homemade, made with egg, cooked
pasta, homemade, made without egg, cooked
pasta, whole grain, 51% whole wheat, remaining enriched semolina, cooked
pasta, whole grain, 51% whole wheat, remaining enriched semolina, dry
pasta, whole grain, 51% whole wheat, remaining unenriched semolina, cooked
pasta, whole grain, 51% whole wheat, remaining unenriched semolina, dry
pasta, whole-wheat, cooked
pasta, whole-wheat, dry
pastrami, beef, 98% fat-free
pastrami, turkey
pastry, pastelitos de guava (guava pastries)
pate de foie gras, canned (goose liver pate), smoked
pate, chicken liver, canned
pate, goose liver, smoked, canned
pate, liver, not specified, canned
pate, truffle flavor
peach nectar, canned, with added ascorbic acid
peach nectar, canned, without added ascorbic acid
peaches, canned, extra heavy syrup pack, solids and liquids
peaches, canned, extra light syrup, solids and liquids
peaches, canned, heavy syrup pack, solids and liquids
peaches, canned, heavy syrup, drained
peaches, canned, juice pack, solids and liquids
peaches, canned, light syrup pack, solids and liquids
peaches, canned, water pack, solids and liquids
peaches, dehydrated (low-moisture), sulfured, stewed
peaches, dehydrated (low-moisture), sulfured, uncooked
peaches, dried, sulfured, stewed, with added sugar
peaches, dried, sulfured, stewed, without added sugar
peaches, dried, sulfured, uncooked
peaches, frozen, sliced, sweetened
peaches, spiced, canned, heavy syrup pack, solids and liquids
peaches, yellow, raw
peanut butter with omega-3, creamy
peanut butter, chunk style, with salt
peanut butter, chunk style, without salt
peanut butter, chunky, vitamin and mineral fortified
peanut butter, reduced sodium
peanut butter, smooth style, with salt
peanut butter, smooth style, without salt
peanut butter, smooth, reduced fat
peanut butter, smooth, vitamin and mineral fortified
peanut flour, defatted
peanut flour, low fat
peanut spread, reduced sugar
peanuts, all types, cooked, boiled, with salt
peanuts, all types, dry-roasted, with salt
peanuts, all types, dry-roasted, without salt
peanuts, all types, oil-roasted, with salt
peanuts, all types, oil-roasted, without salt
peanuts, all types, raw
peanuts, spanish, oil-roasted, with salt
peanuts, spanish, oil-roasted, without salt
peanuts, spanish, raw
peanuts, valencia, oil-roasted, with salt
peanuts, valencia, oil-roasted, without salt
peanuts, valencia, raw
peanuts, virginia, oil-roasted, with salt
peanuts, virginia, oil-roasted, without salt
peanuts, virginia, raw
pear nectar, canned, with added ascorbic acid
pear nectar, canned, without added ascorbic acid
pears, asian, raw
pears, canned, extra heavy syrup pack, solids and liquids
pears, canned, extra light syrup pack, solids and liquids
pears, canned, heavy syrup pack, solids and liquids
pears, canned, heavy syrup, drained
pears, canned, juice pack, solids and liquids
pears, canned, light syrup pack, solids and liquids
pears, canned, water pack, solids and liquids
pears, dried, sulfured, stewed, with added sugar
pears, dried, sulfured, stewed, without added sugar
pears, dried, sulfured, uncooked
pears, raw
pears, raw, bartlett
pears, raw, bosc
pears, raw, green anjou
pears, raw, red anjou
peas and carrots, canned, no salt added, solids and liquids
peas and carrots, canned, regular pack, solids and liquids
peas and carrots, frozen, cooked, boiled, drained, with salt
peas and carrots, frozen, cooked, boiled, drained, without salt
peas and carrots, frozen, unprepared
peas and onions, canned, solids and liquids
peas and onions, frozen, cooked, boiled, drained, with salt
peas and onions, frozen, cooked, boiled, drained, without salt
peas and onions, frozen, unprepared
peas, edible-podded, boiled, drained, without salt
peas, edible-podded, cooked, boiled, drained, with salt
peas, edible-podded, frozen, cooked, boiled, drained, with salt
peas, edible-podded, frozen, cooked, boiled, drained, without salt
peas, edible-podded, frozen, unprepared
peas, edible-podded, raw
peas, green (includes baby and lesuer types), canned, drained solids, unprepared
peas, green, canned, drained solids, rinsed in tap water
peas, green, canned, no salt added, drained solids
peas, green, canned, no salt added, solids and liquids
peas, green, canned, regular pack, solids and liquids
peas, green, canned, seasoned, solids and liquids
peas, green, cooked, boiled, drained, with salt
peas, green, cooked, boiled, drained, without salt
peas, green, frozen, cooked, boiled, drained, with salt
peas, green, frozen, cooked, boiled, drained, without salt
peas, green, frozen, unprepared
peas, green, raw
peas, green, split, mature seeds, raw
peas, mature seeds, sprouted, cooked, boiled, drained, with salt
peas, mature seeds, sprouted, cooked, boiled, drained, without salt
peas, mature seeds, sprouted, raw
peas, split, mature seeds, cooked, boiled, with salt
peas, split, mature seeds, cooked, boiled, without salt
pectin, liquid
pectin, unsweetened, dry mix
pepeao, dried
pepper, banana, raw
peppered loaf, pork, beef
pepperidge farm, 100% whole wheat hamburger buns
pepperidge farm, cinnamon swirl bread
pepperidge farm, deli swirl bread
pepperidge farm, farmhouse 100% whole wheat bread
pepperidge farm, farmhouse hearty white bread
pepperidge farm, farmhouse oatmeal bread
pepperidge farm, farmhouse sourdough bread
pepperidge farm, goldfish, baked snack crackers, cheddar
pepperidge farm, goldfish, baked snack crackers, explosive pizza
pepperidge farm, goldfish, baked snack crackers, original
pepperidge farm, goldfish, baked snack crackers, parmesan
pepperidge farm, goldfish, baked snack crackers, pizza
pepperidge farm, hamburger bun
pepperidge farm, hamburger buns w/sesame
pepperidge farm, jewish rye bread (seedless)
pepperidge farm, light style wheat bread
pepperidge farm, pumpernickel bread
pepperidge farm, raisin cinnamon swirl bread
pepperidge farm, seeded jewish rye bread
pepperidge farm, white bread
pepperidge farm, white hoagie roll
pepperidge farm, whole grain 100% whole wheat bread
pepperidge farm, whole grain 15 grain bread
pepperidge farm, whole grain honey whole wheat bread
pepperidge farm, whole grain oatmeal bread
peppermint, fresh
pepperoni, beef and pork, sliced
peppers, ancho, dried
peppers, chili, green, canned
peppers, hot chile, sun-dried
peppers, hot chili, green, canned, pods, excluding seeds, solids and liquids
peppers, hot chili, green, raw
peppers, hot chili, red, canned, excluding seeds, solids and liquids
peppers, hot chili, red, raw
peppers, hot pickled, canned
peppers, hungarian, raw
peppers, jalapeno, canned, solids and liquids
peppers, jalapeno, raw
peppers, pasilla, dried
peppers, serrano, raw
peppers, sweet, green, canned, solids and liquids
peppers, sweet, green, cooked, boiled, drained, with salt
peppers, sweet, green, cooked, boiled, drained, without salt
peppers, sweet, green, freeze-dried
peppers, sweet, green, frozen, chopped, boiled, drained, without salt
peppers, sweet, green, frozen, chopped, cooked, boiled, drained, with salt
peppers, sweet, green, frozen, chopped, unprepared
peppers, sweet, green, raw
peppers, sweet, green, sauteed
peppers, sweet, red, canned, solids and liquids
peppers, sweet, red, cooked, boiled, drained, with salt
peppers, sweet, red, cooked, boiled, drained, without salt
peppers, sweet, red, freeze-dried
peppers, sweet, red, frozen, chopped, boiled, drained, with salt
peppers, sweet, red, frozen, chopped, boiled, drained, without salt
peppers, sweet, red, frozen, chopped, unprepared
peppers, sweet, red, raw
peppers, sweet, red, sauteed
peppers, sweet, yellow, raw
persimmons, japanese, dried
persimmons, japanese, raw
persimmons, native, raw
pheasant, breast, meat only, raw
pheasant, cooked, total edible
pheasant, leg, meat only, raw
pheasant, raw, meat and skin
pheasant, raw, meat only
phyllo dough
pickle and pimiento loaf, pork
pickle relish, hamburger
pickle relish, hot dog
pickle relish, sweet
pickles, chowchow, with cauliflower onion mustard, sweet
pickles, cucumber, dill or kosher dill
pickles, cucumber, dill, reduced sodium
pickles, cucumber, sour
pickles, cucumber, sour, low sodium
pickles, cucumber, sweet (includes bread and butter pickles)
pickles, cucumber, sweet, low sodium (includes bread and butter pickles)
picnic loaf, pork, beef
pie crust, cookie-type, chocolate, ready crust
pie crust, cookie-type, graham cracker, ready crust
pie crust, cookie-type, prepared from recipe, graham cracker, chilled
pie crust, cookie-type, prepared from recipe, vanilla wafer, chilled
pie crust, deep dish, frozen, baked, made with enriched flour
pie crust, deep dish, frozen, unbaked, made with enriched flour
pie crust, refrigerated, regular, baked
pie crust, refrigerated, regular, unbaked
pie crust, standard-type, dry mix
pie crust, standard-type, dry mix, prepared, baked
pie crust, standard-type, frozen, ready-to-bake, enriched
pie crust, standard-type, frozen, ready-to-bake, enriched, baked
pie crust, standard-type, frozen, ready-to-bake, unenriched
pie crust, standard-type, prepared from recipe, baked
pie crust, standard-type, prepared from recipe, unbaked
pie fillings, apple, canned
pie fillings, blueberry, canned
pie fillings, canned, cherry
pie fillings, cherry, low calorie
pie, apple, commercially prepared, enriched flour
pie, apple, commercially prepared, unenriched flour
pie, apple, prepared from recipe
pie, banana cream, prepared from mix, no-bake type
pie, banana cream, prepared from recipe
pie, blueberry, commercially prepared
pie, blueberry, prepared from recipe
pie, cherry, commercially prepared
pie, cherry, prepared from recipe
pie, chocolate creme, commercially prepared
pie, chocolate mousse, prepared from mix, no-bake type
pie, coconut cream, prepared from mix, no-bake type
pie, coconut creme, commercially prepared
pie, coconut custard, commercially prepared
pie, dutch apple, commercially prepared
pie, egg custard, commercially prepared
pie, fried pies, cherry
pie, fried pies, fruit
pie, fried pies, lemon
pie, lemon meringue, commercially prepared
pie, lemon meringue, prepared from recipe
pie, mince, prepared from recipe
pie, peach
pie, pecan, commercially prepared
pie, pecan, prepared from recipe
pie, pumpkin, commercially prepared
pie, pumpkin, prepared from recipe
pie, vanilla cream, prepared from recipe
pigeon peas (red gram), mature seeds, cooked, boiled, with salt
pigeon peas (red gram), mature seeds, cooked, boiled, without salt
pigeon peas (red gram), mature seeds, raw
pigeonpeas, immature seeds, cooked, boiled, drained, with salt
pigeonpeas, immature seeds, cooked, boiled, drained, without salt
pigeonpeas, immature seeds, raw
piki bread, made from blue cornmeal (hopi)
pillsbury golden layer buttermilk biscuits, artificial flavor, refrigerated dough
pillsbury grands, buttermilk biscuits, refrigerated dough
pillsbury, buttermilk biscuits, artificial flavor, refrigerated dough
pillsbury, chocolate chip cookies, refrigerated dough
pillsbury, cinnamon rolls with icing, refrigerated dough
pillsbury, crusty french loaf, refrigerated dough
pillsbury, traditional fudge brownie mix, dry
pimento, canned
pineapple juice, canned or bottled, unsweetened, with added ascorbic acid
pineapple juice, canned or bottled, unsweetened, without added ascorbic acid
pineapple juice, canned, not from concentrate, unsweetened, with added vitamins a, c and e
pineapple juice, frozen concentrate, unsweetened, diluted with 3 volume water
pineapple juice, frozen concentrate, unsweetened, undiluted
pineapple, canned, extra heavy syrup pack, solids and liquids
pineapple, canned, heavy syrup pack, solids and liquids
pineapple, canned, juice pack, drained
pineapple, canned, juice pack, solids and liquids
pineapple, canned, light syrup pack, solids and liquids
pineapple, canned, water pack, solids and liquids
pineapple, frozen, chunks, sweetened
pineapple, raw, all varieties
pineapple, raw, extra sweet variety
pineapple, raw, traditional varieties
pinon nuts, roasted (navajo)
pitanga, (surinam-cherry), raw
pizza hut 12" cheese pizza, hand-tossed crust
pizza hut 12" cheese pizza, pan crust
pizza hut 12" cheese pizza, thin 'n crispy crust
pizza hut 12" pepperoni pizza, hand-tossed crust
pizza hut 12" pepperoni pizza, pan crust
pizza hut 12" super supreme pizza, hand-tossed crust
pizza hut 14" cheese pizza, hand-tossed crust
pizza hut 14" cheese pizza, pan crust
pizza hut 14" cheese pizza, stuffed crust
pizza hut 14" cheese pizza, thin 'n crispy crust
pizza hut 14" pepperoni pizza, hand-tossed crust
pizza hut 14" pepperoni pizza, pan crust
pizza hut 14" pepperoni pizza, thin 'n crispy crust
pizza hut 14" sausage pizza, hand-tossed crust
pizza hut 14" sausage pizza, pan crust
pizza hut 14" sausage pizza, thin 'n crispy crust
pizza hut 14" super supreme pizza, hand-tossed crust
pizza hut, breadstick, parmesan garlic
pizza rolls, frozen, unprepared
pizza, cheese topping, regular crust, frozen, cooked
pizza, cheese topping, rising crust, frozen, cooked
pizza, cheese topping, thin crust, frozen, cooked
pizza, meat and vegetable topping, regular crust, frozen, cooked
pizza, meat and vegetable topping, rising crust, frozen, cooked
pizza, meat topping, thick crust, frozen, cooked
pizza, pepperoni topping, regular crust, frozen, cooked
plantains, cooked
plantains, green, fried
plantains, raw
plantains, yellow, fried, latino restaurant
plums, canned, heavy syrup, drained
plums, canned, purple, extra heavy syrup pack, solids and liquids
plums, canned, purple, heavy syrup pack, solids and liquids
plums, canned, purple, juice pack, solids and liquids
plums, canned, purple, light syrup pack, solids and liquids
plums, canned, purple, water pack, solids and liquids
plums, dried (prunes), stewed, with added sugar
plums, dried (prunes), stewed, without added sugar
plums, dried (prunes), uncooked
plums, raw
plums, wild (northern plains indians)
poi
pokeberry shoots, (poke), cooked, boiled, drained, with salt
pokeberry shoots, (poke), cooked, boiled, drained, without salt
pokeberry shoots, (poke), raw
polish sausage, pork
pomegranate juice, bottled
pomegranates, raw
popcorn, microwave, low fat and sodium
popcorn, microwave, regular (butter) flavor, made with palm oil
popcorn, sugar syrup/caramel, fat-free
popeyes, biscuit
popeyes, coleslaw
popeyes, fried chicken, mild, breast, meat and skin with breading
popeyes, fried chicken, mild, breast, meat only, skin and breading removed
popeyes, fried chicken, mild, drumstick, meat and skin with breading
popeyes, fried chicken, mild, drumstick, meat only, skin and breading removed
popeyes, fried chicken, mild, skin and breading
popeyes, fried chicken, mild, thigh, meat and skin with breading
popeyes, fried chicken, mild, thigh, meat only, skin and breading removed
popeyes, fried chicken, mild, wing, meat and skin with breading
popeyes, fried chicken, mild, wing, meat only, skin and breading removed
popeyes, mild chicken strips, analyzed 2006
popeyes, spicy chicken strips, analyzed 2006
popovers, dry mix, enriched
popovers, dry mix, unenriched
pork and beef sausage, fresh, cooked
pork and turkey sausage, pre-cooked
pork loin, fresh, backribs, bone-in, cooked-roasted, lean only
pork loin, fresh, backribs, bone-in, raw, lean only
pork sausage rice links, brown and serve, cooked
pork sausage, link/patty, cooked, pan-fried
pork sausage, link/patty, fully cooked, microwaved
pork sausage, link/patty, fully cooked, unheated
pork sausage, link/patty, reduced fat, cooked, pan-fried
pork sausage, link/patty, reduced fat, unprepared
pork sausage, link/patty, unprepared
pork sausage, reduced sodium, cooked
pork, bacon, rendered fat, cooked
pork, cured, bacon, cooked, baked
pork, cured, bacon, cooked, broiled, pan-fried or roasted, reduced sodium
pork, cured, bacon, cooked, microwaved
pork, cured, bacon, pre-sliced, cooked, pan-fried
pork, cured, bacon, unprepared
pork, cured, breakfast strips, raw or unheated
pork, cured, feet, pickled
pork, cured, ham -- water added, rump, bone-in, separable lean and fat, heated, roasted
pork, cured, ham -- water added, rump, bone-in, separable lean and fat, unheated
pork, cured, ham -- water added, rump, bone-in, separable lean only, heated, roasted
pork, cured, ham -- water added, rump, bone-in, separable lean only, unheated
pork, cured, ham -- water added, shank, bone-in, separable lean and fat, heated, roasted
pork, cured, ham -- water added, shank, bone-in, separable lean and fat, unheated
pork, cured, ham -- water added, shank, bone-in, separable lean only, heated, roasted
pork, cured, ham -- water added, shank, bone-in, separable lean only, unheated
pork, cured, ham -- water added, slice, bone-in, separable lean and fat, heated, pan-broil
pork, cured, ham -- water added, slice, bone-in, separable lean and fat, unheated
pork, cured, ham -- water added, slice, bone-in, separable lean only, heated, pan-broil
pork, cured, ham -- water added, slice, bone-in, separable lean only, unheated
pork, cured, ham -- water added, slice, boneless, separable lean and fat, heated, pan-broil
pork, cured, ham -- water added, slice, boneless, separable lean only, heated, pan-broil
pork, cured, ham -- water added, whole, boneless, separable lean and fat, heated, roasted
pork, cured, ham -- water added, whole, boneless, separable lean and fat, unheated
pork, cured, ham -- water added, whole, boneless, separable lean only, heated, roasted
pork, cured, ham -- water added, whole, boneless, separable lean only, unheated
pork, cured, ham and water product, rump, bone-in, separable lean and fat, heated, roasted
pork, cured, ham and water product, rump, bone-in, separable lean and fat, unheated
pork, cured, ham and water product, rump, bone-in, separable lean only, heated, roasted
pork, cured, ham and water product, rump, bone-in, separable lean only, unheated
pork, cured, ham and water product, shank, bone-in, separable lean and fat, heated, roasted
pork, cured, ham and water product, shank, bone-in, separable lean and fat, unheated
pork, cured, ham and water product, shank, bone-in, separable lean only, heated, roasted
pork, cured, ham and water product, shank, bone-in, unheated, separable lean only
pork, cured, ham and water product, slice, bone-in, separable lean and fat, heated, pan-broil
pork, cured, ham and water product, slice, bone-in, separable lean and fat, unheated
pork, cured, ham and water product, slice, bone-in, separable lean only, heated, pan-broil
pork, cured, ham and water product, slice, bone-in, separable lean only, unheated
pork, cured, ham and water product, slice, boneless, separable lean and fat, heated, pan-broil
pork, cured, ham and water product, slice, boneless, separable lean only, heated, pan-broil
pork, cured, ham and water product, whole, boneless, separable lean and fat, heated, roasted
pork, cured, ham and water product, whole, boneless, separable lean and fat, unheated
pork, cured, ham and water product, whole, boneless, separable lean only, heated, roasted
pork, cured, ham and water product, whole, boneless, separable lean only, unheated
pork, cured, ham with natural juices, rump, bone-in, separable lean and fat, heated, roasted
pork, cured, ham with natural juices, rump, bone-in, separable lean and fat, unheated
pork, cured, ham with natural juices, rump, bone-in, separable lean only, heated, roasted
pork, cured, ham with natural juices, rump, bone-in, separable lean only, unheated
pork, cured, ham with natural juices, shank, bone-in, separable lean and fat, heated, roasted
pork, cured, ham with natural juices, shank, bone-in, separable lean and fat, unheated
pork, cured, ham with natural juices, shank, bone-in, separable lean only, heated, roasted
pork, cured, ham with natural juices, shank, bone-in, separable lean only, unheated
pork, cured, ham with natural juices, slice, bone-in, separable lean and fat, heated, pan-broil
pork, cured, ham with natural juices, slice, bone-in, separable lean and fat, unheated
pork, cured, ham with natural juices, slice, bone-in, separable lean only, heated, pan-broil
pork, cured, ham with natural juices, slice, bone-in, separable lean only, unheated
pork, cured, ham with natural juices, slice, boneless, separable lean and fat, heated, pan-broil
pork, cured, ham with natural juices, slice, boneless, separable lean only, heated, pan-broil
pork, cured, ham with natural juices, spiral slice, boneless, separable lean and fat, heated, roasted
pork, cured, ham with natural juices, spiral slice, boneless, separable lean and fat, unheated
pork, cured, ham with natural juices, spiral slice, boneless, separable lean only, unheated
pork, cured, ham with natural juices, spiral slice, meat only, boneless, separable lean only, heated, roasted
pork, cured, ham with natural juices, whole, boneless, separable lean and fat, heated, roasted
pork, cured, ham with natural juices, whole, boneless, separable lean and fat, unheated
pork, cured, ham with natural juices, whole, boneless, separable lean only, heated, roasted
pork, cured, ham with natural juices, whole, boneless, separable lean only, unheated
pork, cured, ham, boneless, extra lean (approximately 5% fat), roasted
pork, cured, ham, boneless, extra lean and regular, roasted
pork, cured, ham, boneless, extra lean and regular, unheated
pork, cured, ham, boneless, low sodium, extra lean (approximately 5% fat), roasted
pork, cured, ham, boneless, low sodium, extra lean and regular, roasted
pork, cured, ham, boneless, regular (approximately 11% fat), roasted
pork, cured, ham, center slice, country-style, separable lean only, raw
pork, cured, ham, center slice, separable lean and fat, unheated
pork, cured, ham, extra lean (approximately 4% fat), canned, roasted
pork, cured, ham, extra lean (approximately 4% fat), canned, unheated
pork, cured, ham, extra lean and regular, canned, roasted
pork, cured, ham, extra lean and regular, canned, unheated
pork, cured, ham, low sodium, lean and fat, cooked
pork, cured, ham, patties, unheated
pork, cured, ham, regular (approximately 13% fat), canned, roasted
pork, cured, ham, rump, bone-in, separable lean and fat, heated, roasted
pork, cured, ham, rump, bone-in, separable lean and fat, unheated
pork, cured, ham, rump, bone-in, separable lean only, heated, roasted
pork, cured, ham, rump, bone-in, separable lean only, unheated
pork, cured, ham, separable fat, boneless, heated
pork, cured, ham, separable fat, boneless, unheated
pork, cured, ham, shank, bone-in, separable lean and fat, heated, roasted
pork, cured, ham, shank, bone-in, separable lean and fat, unheated
pork, cured, ham, shank, bone-in, separable lean only, heated, roasted
pork, cured, ham, shank, bone-in, separable lean only, unheated
pork, cured, ham, slice, bone-in, separable lean and fat, heated, pan-broil
pork, cured, ham, slice, bone-in, separable lean and fat, unheated
pork, cured, ham, slice, bone-in, separable lean only, heated, pan-broil
pork, cured, ham, slice, bone-in, separable lean only, unheated
pork, cured, ham, steak, boneless, extra lean, unheated
pork, cured, ham, whole, separable lean and fat, unheated
pork, cured, ham, whole, separable lean only, roasted
pork, cured, ham, whole, separable lean only, unheated
pork, cured, salt pork, raw
pork, cured, separable fat (from ham and arm picnic), roasted
pork, cured, separable fat (from ham and arm picnic), unheated
pork, cured, shoulder, arm picnic, separable lean and fat, roasted
pork, cured, shoulder, arm picnic, separable lean only, roasted
pork, cured, shoulder, blade roll, separable lean and fat, roasted
pork, cured, shoulder, blade roll, separable lean and fat, unheated
pork, fresh, backfat, raw
pork, fresh, backribs, separable lean and fat, cooked, roasted
pork, fresh, backribs, separable lean and fat, raw
pork, fresh, belly, raw
pork, fresh, blade, (chops), boneless, separable lean and fat, cooked, broiled
pork, fresh, carcass, separable lean and fat, raw
pork, fresh, composite of separable fat, with added solution, cooked
pork, fresh, composite of separable fat, with added solution, raw
pork, fresh, composite of trimmed leg, loin, shoulder, and spareribs, (includes cuts to be cured), separable lean and fat, raw
pork, fresh, composite of trimmed retail cuts (leg, loin, and shoulder), separable lean only, cooked
pork, fresh, composite of trimmed retail cuts (leg, loin, shoulder), separable lean only, raw
pork, fresh, composite of trimmed retail cuts (leg, loin, shoulder, and spareribs), separable lean and fat, cooked
pork, fresh, composite of trimmed retail cuts (leg, loin, shoulder, and spareribs), separable lean and fat, raw
pork, fresh, composite of trimmed retail cuts (loin and shoulder blade), separable lean and fat, cooked
pork, fresh, composite of trimmed retail cuts (loin and shoulder blade), separable lean and fat, raw
pork, fresh, composite of trimmed retail cuts (loin and shoulder blade), separable lean only, cooked
pork, fresh, composite of trimmed retail cuts (loin and shoulder blade), separable lean only, raw
pork, fresh, enhanced, loin, tenderloin, separable lean only, raw
pork, fresh, ground, cooked
pork, fresh, ground, raw
pork, fresh, leg (ham), rump half, separable lean and fat, cooked, roasted
pork, fresh, leg (ham), rump half, separable lean and fat, raw
pork, fresh, leg (ham), rump half, separable lean only, cooked, roasted
pork, fresh, leg (ham), rump half, separable lean only, raw
pork, fresh, leg (ham), shank half, separable lean and fat, cooked, roasted
pork, fresh, leg (ham), shank half, separable lean and fat, raw
pork, fresh, leg (ham), shank half, separable lean only, cooked, roasted
pork, fresh, leg (ham), shank half, separable lean only, raw
pork, fresh, leg (ham), whole, separable lean and fat, cooked, roasted
pork, fresh, leg (ham), whole, separable lean and fat, raw
pork, fresh, leg (ham), whole, separable lean only, cooked, roasted
pork, fresh, leg (ham), whole, separable lean only, raw
pork, fresh, loin, blade (chops or roasts), bone-in, separable lean and fat, raw
pork, fresh, loin, blade (chops or roasts), bone-in, separable lean only, raw
pork, fresh, loin, blade (chops or roasts), boneless, separable lean and fat only, raw
pork, fresh, loin, blade (chops or roasts), boneless, separable lean only, raw
pork, fresh, loin, blade (chops), bone-in, separable lean and fat, cooked, braised
pork, fresh, loin, blade (chops), bone-in, separable lean and fat, cooked, broiled
pork, fresh, loin, blade (chops), bone-in, separable lean and fat, cooked, pan-fried
pork, fresh, loin, blade (chops), bone-in, separable lean only, cooked, braised
pork, fresh, loin, blade (chops), bone-in, separable lean only, cooked, broiled
pork, fresh, loin, blade (chops), bone-in, separable lean only, cooked, pan-fried
pork, fresh, loin, blade (chops), boneless, separable lean only, boneless, cooked, broiled
pork, fresh, loin, blade (roasts), bone-in, separable lean and fat, cooked, roasted
pork, fresh, loin, blade (roasts), bone-in, separable lean only, cooked, roasted
pork, fresh, loin, blade (roasts), boneless, separable lean and fat, cooked, roasted
pork, fresh, loin, blade (roasts), boneless, separable lean only, cooked, roasted
pork, fresh, loin, center loin (chops), bone-in, separable lean and fat, cooked, braised
pork, fresh, loin, center loin (chops), bone-in, separable lean and fat, cooked, broiled
pork, fresh, loin, center loin (chops), bone-in, separable lean and fat, cooked, pan-fried
pork, fresh, loin, center loin (chops), bone-in, separable lean and fat, raw
pork, fresh, loin, center loin (chops), bone-in, separable lean only, cooked, braised
pork, fresh, loin, center loin (chops), bone-in, separable lean only, cooked, broiled
pork, fresh, loin, center loin (chops), bone-in, separable lean only, cooked, pan-fried
pork, fresh, loin, center loin (chops), bone-in, separable lean only, raw
pork, fresh, loin, center loin (chops), boneless, separable lean and fat, cooked, pan-broiled
pork, fresh, loin, center loin (chops), boneless, separable lean and fat, raw
pork, fresh, loin, center loin (chops), boneless, separable lean only, cooked, pan-broiled
pork, fresh, loin, center loin (chops), boneless, separable lean only, raw
pork, fresh, loin, center loin (roasts), bone-in, separable lean and fat, cooked, roasted
pork, fresh, loin, center loin (roasts), bone-in, separable lean only, cooked, roasted
pork, fresh, loin, center rib (chops or roasts), bone-in, separable lean and fat, raw
pork, fresh, loin, center rib (chops or roasts), bone-in, separable lean only, raw
pork, fresh, loin, center rib (chops or roasts), boneless, separable lean and fat, raw
pork, fresh, loin, center rib (chops or roasts), boneless, separable lean only, raw
pork, fresh, loin, center rib (chops), bone-in, separable lean and fat, cooked, braised
pork, fresh, loin, center rib (chops), bone-in, separable lean and fat, cooked, broiled
pork, fresh, loin, center rib (chops), bone-in, separable lean and fat, cooked, pan-fried
pork, fresh, loin, center rib (chops), bone-in, separable lean only, cooked, braised
pork, fresh, loin, center rib (chops), bone-in, separable lean only, cooked, broiled
pork, fresh, loin, center rib (chops), bone-in, separable lean only, cooked, pan-fried
pork, fresh, loin, center rib (chops), boneless, separable lean and fat, cooked, braised
pork, fresh, loin, center rib (chops), boneless, separable lean and fat, cooked, broiled
pork, fresh, loin, center rib (chops), boneless, separable lean and fat, cooked, pan-fried
pork, fresh, loin, center rib (chops), boneless, separable lean only, cooked, braised
pork, fresh, loin, center rib (chops), boneless, separable lean only, cooked, broiled
pork, fresh, loin, center rib (chops), boneless, separable lean only, cooked, pan-fried
pork, fresh, loin, center rib (roasts), bone-in, separable lean and fat, cooked, roasted
pork, fresh, loin, center rib (roasts), bone-in, separable lean only, cooked, roasted
pork, fresh, loin, center rib (roasts), boneless, separable lean and fat, cooked, roasted
pork, fresh, loin, center rib (roasts), boneless, separable lean only, cooked, roasted
pork, fresh, loin, country-style ribs, separable lean and fat, bone-in, cooked, broiled
pork, fresh, loin, country-style ribs, separable lean and fat, bone-in, cooked, roasted
pork, fresh, loin, country-style ribs, separable lean and fat, boneless, cooked, broiled
pork, fresh, loin, country-style ribs, separable lean and fat, boneless, cooked, roasted
pork, fresh, loin, country-style ribs, separable lean and fat, cooked, braised
pork, fresh, loin, country-style ribs, separable lean and fat, raw
pork, fresh, loin, country-style ribs, separable lean only, bone-in, cooked, broiled
pork, fresh, loin, country-style ribs, separable lean only, bone-in, cooked, roasted
pork, fresh, loin, country-style ribs, separable lean only, boneless, cooked, broiled
pork, fresh, loin, country-style ribs, separable lean only, boneless, cooked, roasted
pork, fresh, loin, country-style ribs, separable lean only, cooked, braised
pork, fresh, loin, country-style ribs, separable lean only, raw
pork, fresh, loin, sirloin (chops or roasts), bone-in, separable lean and fat, raw
pork, fresh, loin, sirloin (chops or roasts), bone-in, separable lean only, raw
pork, fresh, loin, sirloin (chops or roasts), boneless, separable lean and fat, raw
pork, fresh, loin, sirloin (chops or roasts), boneless, separable lean only, raw
pork, fresh, loin, sirloin (chops), bone-in, separable lean and fat, cooked, braised
pork, fresh, loin, sirloin (chops), bone-in, separable lean and fat, cooked, broiled
pork, fresh, loin, sirloin (chops), bone-in, separable lean only, cooked, braised
pork, fresh, loin, sirloin (chops), bone-in, separable lean only, cooked, broiled
pork, fresh, loin, sirloin (chops), boneless, separable lean and fat, cooked, braised
pork, fresh, loin, sirloin (chops), boneless, separable lean and fat, cooked, broiled
pork, fresh, loin, sirloin (chops), boneless, separable lean only, cooked, braised
pork, fresh, loin, sirloin (chops), boneless, separable lean only, cooked, broiled
pork, fresh, loin, sirloin (roasts), bone-in, separable lean and fat, cooked, roasted
pork, fresh, loin, sirloin (roasts), bone-in, separable lean only, cooked, roasted
pork, fresh, loin, sirloin (roasts), boneless, separable lean and fat, cooked, roasted
pork, fresh, loin, sirloin (roasts), boneless, separable lean only, cooked, roasted
pork, fresh, loin, tenderloin, separable lean and fat, cooked, broiled
pork, fresh, loin, tenderloin, separable lean and fat, cooked, roasted
pork, fresh, loin, tenderloin, separable lean and fat, raw
pork, fresh, loin, tenderloin, separable lean and fat, with added solution, cooked, roasted
pork, fresh, loin, tenderloin, separable lean and fat, with added solution, raw
pork, fresh, loin, tenderloin, separable lean only, cooked, broiled
pork, fresh, loin, tenderloin, separable lean only, cooked, roasted
pork, fresh, loin, tenderloin, separable lean only, raw
pork, fresh, loin, tenderloin, separable lean only, with added solution, cooked, roasted
pork, fresh, loin, top loin (chops), boneless, separable lean and fat, cooked, braised
pork, fresh, loin, top loin (chops), boneless, separable lean and fat, cooked, broiled
pork, fresh, loin, top loin (chops), boneless, separable lean and fat, cooked, pan-fried
pork, fresh, loin, top loin (chops), boneless, separable lean and fat, raw
pork, fresh, loin, top loin (chops), boneless, separable lean and fat, with added solution, cooked, broiled
pork, fresh, loin, top loin (chops), boneless, separable lean and fat, with added solution, cooked, pan-broiled
pork, fresh, loin, top loin (chops), boneless, separable lean and fat, with added solution, raw
pork, fresh, loin, top loin (chops), boneless, separable lean only, cooked, braised
pork, fresh, loin, top loin (chops), boneless, separable lean only, cooked, broiled
pork, fresh, loin, top loin (chops), boneless, separable lean only, cooked, pan-fried
pork, fresh, loin, top loin (chops), boneless, separable lean only, raw
pork, fresh, loin, top loin (chops), boneless, separable lean only, with added solution, cooked, broiled
pork, fresh, loin, top loin (chops), boneless, separable lean only, with added solution, cooked, pan-broiled
pork, fresh, loin, top loin (chops), boneless, separable lean only, with added solution, raw
pork, fresh, loin, top loin (roasts), boneless, separable lean and fat, cooked, roasted
pork, fresh, loin, top loin (roasts), boneless, separable lean and fat, raw
pork, fresh, loin, top loin (roasts), boneless, separable lean only, cooked, roasted
pork, fresh, loin, top loin (roasts), boneless, separable lean only, raw
pork, fresh, loin, whole, separable lean and fat, cooked, braised
pork, fresh, loin, whole, separable lean and fat, cooked, broiled
pork, fresh, loin, whole, separable lean and fat, cooked, roasted
pork, fresh, loin, whole, separable lean and fat, raw
pork, fresh, loin, whole, separable lean only, cooked, braised
pork, fresh, loin, whole, separable lean only, cooked, broiled
pork, fresh, loin, whole, separable lean only, cooked, roasted
pork, fresh, loin, whole, separable lean only, raw
pork, fresh, separable fat, cooked
pork, fresh, separable fat, raw
pork, fresh, shoulder, (boston butt), blade (steaks), separable lean and fat, cooked, braised
pork, fresh, shoulder, (boston butt), blade (steaks), separable lean and fat, raw
pork, fresh, shoulder, (boston butt), blade (steaks), separable lean and fat, with added solution, cooked, braised
pork, fresh, shoulder, (boston butt), blade (steaks), separable lean and fat,with added solution, raw
pork, fresh, shoulder, (boston butt), blade (steaks), separable lean only, cooked, braised
pork, fresh, shoulder, (boston butt), blade (steaks), separable lean only, raw
pork, fresh, shoulder, (boston butt), blade (steaks), separable lean only, with added solution cooked, braised
pork, fresh, shoulder, (boston butt), blade (steaks), separable lean only, with added solution, raw
pork, fresh, shoulder, arm picnic, separable lean and fat, cooked, braised
pork, fresh, shoulder, arm picnic, separable lean and fat, cooked, roasted
pork, fresh, shoulder, arm picnic, separable lean and fat, raw
pork, fresh, shoulder, arm picnic, separable lean only, cooked, braised
pork, fresh, shoulder, arm picnic, separable lean only, cooked, roasted
pork, fresh, shoulder, arm picnic, separable lean only, raw
pork, fresh, shoulder, blade, boston (roasts), separable lean and fat, cooked, roasted
pork, fresh, shoulder, blade, boston (roasts), separable lean only, cooked, roasted
pork, fresh, shoulder, blade, boston (steaks), separable lean and fat, cooked, broiled
pork, fresh, shoulder, blade, boston (steaks), separable lean only, cooked, broiled
pork, fresh, shoulder, whole, separable lean and fat, cooked, roasted
pork, fresh, shoulder, whole, separable lean and fat, raw
pork, fresh, shoulder, whole, separable lean only, cooked, roasted
pork, fresh, shoulder, whole, separable lean only, raw
pork, fresh, spareribs, separable lean and fat, cooked, braised
pork, fresh, spareribs, separable lean and fat, cooked, roasted
pork, fresh, spareribs, separable lean and fat, raw
pork, fresh, variety meats and by-products, brain, cooked, braised
pork, fresh, variety meats and by-products, brain, raw
pork, fresh, variety meats and by-products, chitterlings, cooked, simmered
pork, fresh, variety meats and by-products, chitterlings, raw
pork, fresh, variety meats and by-products, ears, frozen, cooked, simmered
pork, fresh, variety meats and by-products, ears, frozen, raw
pork, fresh, variety meats and by-products, feet, cooked, simmered
pork, fresh, variety meats and by-products, feet, raw
pork, fresh, variety meats and by-products, heart, cooked, braised
pork, fresh, variety meats and by-products, heart, raw
pork, fresh, variety meats and by-products, jowl, raw
pork, fresh, variety meats and by-products, kidneys, cooked, braised
pork, fresh, variety meats and by-products, kidneys, raw
pork, fresh, variety meats and by-products, leaf fat, raw
pork, fresh, variety meats and by-products, liver, cooked, braised
pork, fresh, variety meats and by-products, liver, raw
pork, fresh, variety meats and by-products, lungs, cooked, braised
pork, fresh, variety meats and by-products, lungs, raw
pork, fresh, variety meats and by-products, mechanically separated, raw
pork, fresh, variety meats and by-products, pancreas, cooked, braised
pork, fresh, variety meats and by-products, pancreas, raw
pork, fresh, variety meats and by-products, spleen, cooked, braised
pork, fresh, variety meats and by-products, spleen, raw
pork, fresh, variety meats and by-products, stomach, cooked, simmered
pork, fresh, variety meats and by-products, stomach, raw
pork, fresh, variety meats and by-products, tail, cooked, simmered
pork, fresh, variety meats and by-products, tail, raw
pork, fresh, variety meats and by-products, tongue, cooked, braised
pork, fresh, variety meats and by-products, tongue, raw
pork, ground, 72% lean / 28% fat, cooked, crumbles
pork, ground, 72% lean / 28% fat, cooked, pan-broiled
pork, ground, 84% lean / 16% fat, cooked, crumbles
pork, ground, 84% lean / 16% fat, cooked, pan-broiled
pork, ground, 84% lean / 16% fat, raw
pork, ground, 96% lean / 4% fat, cooked, crumbles
pork, ground, 96% lean / 4% fat, cooked, pan-broiled
pork, ground, 96% lean / 4% fat, raw
pork, leg cap steak, boneless, separable lean and fat, raw
pork, leg sirloin tip roast, boneless, separable lean and fat, cooked, braised
pork, leg sirloin tip roast, boneless, separable lean and fat, raw
pork, loin, leg cap steak, boneless, separable lean and fat, cooked, broiled
pork, oriental style, dehydrated
pork, pickled pork hocks
pork, shoulder breast, boneless, separable lean and fat, cooked, broiled
pork, shoulder breast, boneless, separable lean and fat, raw
pork, shoulder petite tender, boneless, separable lean and fat, raw
pork, shoulder, petite tender, boneless, separable lean and fat, cooked, broiled
potato chips, without salt, reduced fat
potato flour
potato pancakes
potato puffs, frozen, oven-heated
potato puffs, frozen, unprepared
potato salad with egg
potato salad, home-prepared
potato soup, instant, dry mix
potatoes, au gratin, dry mix, prepared with water, whole milk and butter
potatoes, au gratin, dry mix, unprepared
potatoes, au gratin, home-prepared from recipe using butter
potatoes, au gratin, home-prepared from recipe using margarine
potatoes, baked, flesh and skin, with salt
potatoes, baked, flesh and skin, without salt
potatoes, baked, flesh, with salt
potatoes, baked, flesh, without salt
potatoes, baked, skin only, with salt
potatoes, baked, skin, without salt
potatoes, boiled, cooked in skin, flesh, with salt
potatoes, boiled, cooked in skin, flesh, without salt
potatoes, boiled, cooked in skin, skin, with salt
potatoes, boiled, cooked in skin, skin, without salt
potatoes, boiled, cooked without skin, flesh, with salt
potatoes, boiled, cooked without skin, flesh, without salt
potatoes, canned, drained solids
potatoes, canned, drained solids, no salt added
potatoes, canned, solids and liquids
potatoes, flesh and skin, raw
potatoes, french fried, all types, salt added in processing, frozen, home-prepared, oven heated
potatoes, french fried, all types, salt added in processing, frozen, unprepared
potatoes, french fried, all types, salt not added in processing, frozen, as purchased
potatoes, french fried, all types, salt not added in processing, frozen, oven-heated
potatoes, french fried, cottage-cut, salt not added in processing, frozen, as purchased
potatoes, french fried, cottage-cut, salt not added in processing, frozen, oven-heated
potatoes, french fried, crinkle or regular cut, salt added in processing, frozen, as purchased
potatoes, french fried, crinkle or regular cut, salt added in processing, frozen, oven-heated
potatoes, french fried, cross cut, frozen, unprepared
potatoes, french fried, shoestring, salt added in processing, frozen, as purchased
potatoes, french fried, shoestring, salt added in processing, frozen, oven-heated
potatoes, french fried, steak cut, salt not added in processing, frozen, unprepared
potatoes, french fried, steak fries, salt added in processing, frozen, as purchased
potatoes, french fried, steak fries, salt added in processing, frozen, oven-heated
potatoes, french fried, wedge cut, frozen, unprepared
potatoes, frozen, french fried, par fried, cottage-cut, prepared, heated in oven, with salt
potatoes, frozen, french fried, par fried, extruded, prepared, heated in oven, without salt
potatoes, frozen, french fried, par fried, extruded, unprepared
potatoes, frozen, whole, cooked, boiled, drained, with salt
potatoes, frozen, whole, cooked, boiled, drained, without salt
potatoes, frozen, whole, unprepared
potatoes, hash brown, frozen, plain, prepared, pan fried in canola oil
potatoes, hash brown, frozen, plain, unprepared
potatoes, hash brown, frozen, with butter sauce, prepared
potatoes, hash brown, frozen, with butter sauce, unprepared
potatoes, hash brown, home-prepared
potatoes, hash brown, refrigerated, prepared, pan-fried in canola oil
potatoes, hash brown, refrigerated, unprepared
potatoes, mashed, dehydrated, flakes without milk, dry form
potatoes, mashed, dehydrated, granules with milk, dry form
potatoes, mashed, dehydrated, granules without milk, dry form
potatoes, mashed, dehydrated, prepared from flakes without milk, whole milk and butter added
potatoes, mashed, dehydrated, prepared from flakes without milk, whole milk and margarine added
potatoes, mashed, dehydrated, prepared from granules with milk, water and margarine added
potatoes, mashed, dehydrated, prepared from granules without milk, whole milk and butter added
potatoes, mashed, home-prepared, whole milk added
potatoes, mashed, home-prepared, whole milk and butter added
potatoes, mashed, home-prepared, whole milk and margarine added
potatoes, mashed, prepared from granules, without milk, whole milk and margarine
potatoes, mashed, ready-to-eat
potatoes, microwaved, cooked in skin, flesh and skin, without salt
potatoes, microwaved, cooked in skin, flesh, with salt
potatoes, microwaved, cooked in skin, flesh, without salt
potatoes, microwaved, cooked in skin, skin, without salt
potatoes, microwaved, cooked, in skin, flesh and skin, with salt
potatoes, microwaved, cooked, in skin, skin with salt
potatoes, o'brien, frozen, prepared
potatoes, o'brien, frozen, unprepared
potatoes, o'brien, home-prepared
potatoes, raw, skin
potatoes, red, flesh and skin, baked
potatoes, red, flesh and skin, raw
potatoes, roasted, salt added in processing, frozen, unprepared
potatoes, russet, flesh and skin, baked
potatoes, russet, flesh and skin, raw
potatoes, scalloped, dry mix, prepared with water, whole milk and butter
potatoes, scalloped, dry mix, unprepared
potatoes, scalloped, home-prepared with butter
potatoes, scalloped, home-prepared with margarine
potatoes, white, flesh and skin, baked
potatoes, white, flesh and skin, raw
potatoes, yellow fleshed, french fried, frozen, unprepared
potatoes, yellow fleshed, hash brown, shredded, salt added in processing, frozen, unprepared
potatoes, yellow fleshed, roasted, salt added in processing, frozen, unprepared
potsticker or wonton, pork and vegetable, frozen, unprepared
poultry salad sandwich spread
poultry, mechanically deboned, from backs and necks with skin, raw
poultry, mechanically deboned, from backs and necks without skin, raw
poultry, mechanically deboned, from mature hens, raw
prairie turnips, boiled (northern plains indians)
prairie turnips, raw (northern plains indians)
prego pasta, chunky garden combination italian sauce, ready-to-serve
prego pasta, chunky garden mushroom and green pepper italian sauce, ready-to-serve
prego pasta, chunky garden mushroom supreme italian sauce, ready-to-serve
prego pasta, chunky garden tomato, onion and garlic italian sauce, ready-to-serve
prego pasta, diced onion and garlic italian sauce, ready-to-serve
prego pasta, flavored with meat italian sauce, ready-to-serve
prego pasta, fresh mushroom italian sauce, ready-to-serve
prego pasta, garlic supreme italian sauce, ready-to-serve
prego pasta, heart smart- ricotta parmesan italian sauce, ready-to-serve
prego pasta, heart smart- roasted red pepper and garlic italian sauce, ready-to-serve
prego pasta, heart smart- traditional sauce, ready-to-serve
prego pasta, italian sausage and garlic italian sauce, ready-to-serve
prego pasta, mini meatball italian sauce, ready-to-serve
prego pasta, mushroom and garlic italian sauce, ready-to-serve
prego pasta, mushroom and parmesan italian sauce, ready-to-serve
prego pasta, organic mushroom italian sauce, ready-to-serve
prego pasta, organic tomato and basil italian sauce, ready-to-serve
prego pasta, roasted garlic parmesan italian sauce, ready-to-serve
prego pasta, tomato, basil and garlic italian sauce, ready-to-serve
prego pasta, traditional italian sauce, ready-to-serve
prego pasta, zesty mushroom italian sauce, ready-to-serve
pretzels, soft
pretzels, soft, unsalted
prickly pears, broiled (northern plains indians)
prickly pears, raw
prickly pears, raw (northern plains indians)
protein supplement, milk based, muscle milk light, powder
protein supplement, milk based, muscle milk, powder
prune juice, canned
prune puree
prunes, canned, heavy syrup pack, solids and liquids
prunes, dehydrated (low-moisture), stewed
prunes, dehydrated (low-moisture), uncooked
pudding, lemon, dry mix, regular, prepared with sugar, egg yolk and water
puddings, all flavors except chocolate, low calorie, instant, dry mix
puddings, all flavors except chocolate, low calorie, regular, dry mix
puddings, banana, dry mix, instant
puddings, banana, dry mix, instant, prepared with 2% milk
puddings, banana, dry mix, instant, prepared with whole milk
puddings, banana, dry mix, instant, with added oil
puddings, banana, dry mix, regular
puddings, banana, dry mix, regular, prepared with 2% milk
puddings, banana, dry mix, regular, prepared with whole milk
puddings, banana, dry mix, regular, with added oil
puddings, chocolate flavor, low calorie, instant, dry mix
puddings, chocolate flavor, low calorie, regular, dry mix
puddings, chocolate, dry mix, instant
puddings, chocolate, dry mix, instant, prepared with 2% milk
puddings, chocolate, dry mix, instant, prepared with whole milk
puddings, chocolate, dry mix, regular
puddings, chocolate, dry mix, regular, prepared with 2% milk
puddings, chocolate, dry mix, regular, prepared with whole milk
puddings, chocolate, ready-to-eat
puddings, chocolate, ready-to-eat, fat free
puddings, coconut cream, dry mix, instant
puddings, coconut cream, dry mix, instant, prepared with 2% milk
puddings, coconut cream, dry mix, instant, prepared with whole milk
puddings, coconut cream, dry mix, regular
puddings, coconut cream, dry mix, regular, prepared with 2% milk
puddings, coconut cream, dry mix, regular, prepared with whole milk
puddings, lemon, dry mix, instant
puddings, lemon, dry mix, instant, prepared with 2% milk
puddings, lemon, dry mix, instant, prepared with whole milk
puddings, lemon, dry mix, regular
puddings, lemon, dry mix, regular, with added oil, potassium, sodium
puddings, rice, dry mix
puddings, rice, dry mix, prepared with 2% milk
puddings, rice, dry mix, prepared with whole milk
puddings, rice, ready-to-eat
puddings, tapioca, dry mix
puddings, tapioca, dry mix, prepared with 2% milk
puddings, tapioca, dry mix, prepared with whole milk
puddings, tapioca, dry mix, with no added salt
puddings, tapioca, ready-to-eat
puddings, tapioca, ready-to-eat, fat free
puddings, vanilla, dry mix, instant
puddings, vanilla, dry mix, instant, prepared with whole milk
puddings, vanilla, dry mix, regular
puddings, vanilla, dry mix, regular, prepared with 2% milk
puddings, vanilla, dry mix, regular, prepared with whole milk
puddings, vanilla, dry mix, regular, with added oil
puddings, vanilla, ready-to-eat
puddings, vanilla, ready-to-eat, fat free
puff pastry, frozen, ready-to-bake
puff pastry, frozen, ready-to-bake, baked
pulled pork in barbecue sauce
pummelo, raw
pumpkin flowers, cooked, boiled, drained, without salt
pumpkin flowers, raw
pumpkin leaves, cooked, boiled, drained, with salt
pumpkin leaves, cooked, boiled, drained, without salt
pumpkin leaves, raw
pumpkin pie mix, canned
pumpkin, canned, with salt
pumpkin, canned, without salt
pumpkin, cooked, boiled, drained, with salt
pumpkin, cooked, boiled, drained, without salt
pumpkin, flowers, cooked, boiled, drained, with salt
pumpkin, raw
purslane, cooked, boiled, drained, with salt
purslane, cooked, boiled, drained, without salt
purslane, raw
quail, breast, meat only, raw
quail, cooked, total edible
quail, meat and skin, raw
quail, meat only, raw
quinces, raw
quinoa, cooked
quinoa, uncooked
radicchio, raw
radish seeds, sprouted, raw
radishes, hawaiian style, pickled
radishes, oriental, cooked, boiled, drained, with salt
radishes, oriental, cooked, boiled, drained, without salt
radishes, oriental, dried
radishes, oriental, raw
radishes, raw
radishes, white icicle, raw
raisins, golden seedless
raisins, seeded
raisins, seedless
rambutan, canned, syrup pack
raspberries, canned, red, heavy syrup pack, solids and liquids
raspberries, frozen, red, sweetened
raspberries, frozen, unsweetened
raspberries, raw
raspberries, wild (northern plains indians)
ravioli, cheese with tomato sauce, frozen, not prepared, includes regular and light entrees
ravioli, cheese-filled, canned
ravioli, meat-filled, with tomato sauce or meat sauce, canned
reddi wip fat free whipped topping
refried beans, canned, fat-free
refried beans, canned, traditional style (includes usda commodity)
refried beans, canned, traditional, reduced sodium
refried beans, canned, vegetarian
rennin, chocolate, dry mix, prepared with 2% milk
rennin, chocolate, dry mix, prepared with whole milk
rennin, vanilla, dry mix, prepared with 2% milk
rennin, vanilla, dry mix, prepared with whole milk
restaurant, chinese, beef and vegetables
restaurant, chinese, chicken and vegetables
restaurant, chinese, chicken chow mein
restaurant, chinese, egg rolls, assorted
restaurant, chinese, fried rice, without meat
restaurant, chinese, general tso's chicken
restaurant, chinese, kung pao chicken
restaurant, chinese, lemon chicken
restaurant, chinese, orange chicken
restaurant, chinese, sesame chicken
restaurant, chinese, shrimp and vegetables
restaurant, chinese, sweet and sour chicken
restaurant, chinese, sweet and sour pork
restaurant, chinese, vegetable chow mein, without meat or noodles
restaurant, chinese, vegetable lo mein, without meat
restaurant, family style, chicken fingers, from kid's menu
restaurant, family style, chicken tenders
restaurant, family style, chili with meat and beans
restaurant, family style, coleslaw
restaurant, family style, fish fillet, battered or breaded, fried
restaurant, family style, french fries
restaurant, family style, fried mozzarella sticks
restaurant, family style, hash browns
restaurant, family style, macaroni & cheese, from kids' menu
restaurant, family style, onion rings
restaurant, family style, shrimp, breaded and fried
restaurant, family style, sirloin steak
restaurant, family style, spaghetti and meatballs
restaurant, italian, cheese ravioli with marinara sauce
restaurant, italian, chicken parmesan without pasta
restaurant, italian, lasagna with meat
restaurant, italian, spaghetti with meat sauce
restaurant, italian, spaghetti with pomodoro sauce (no meat)
restaurant, latino, arepa (unleavened cornmeal bread)
restaurant, latino, arroz con frijoles negros (rice and black beans)
restaurant, latino, arroz con grandules (rice and pigeonpeas)
restaurant, latino, arroz con habichuelas colorados (rice and red beans)
restaurant, latino, arroz con leche (rice pudding)
restaurant, latino, black bean soup
restaurant, latino, bunuelos (fried yeast bread)
restaurant, latino, chicken and rice, entree, prepared
restaurant, latino, empanadas, beef, prepared
restaurant, latino, pupusas con frijoles (pupusas, bean)
restaurant, latino, pupusas con queso (pupusas, cheese)
restaurant, latino, pupusas del cerdo (pupusas, pork)
restaurant, latino, tamale, corn
restaurant, latino, tamale, pork
restaurant, latino, tripe soup
restaurant, mexican, cheese enchilada
restaurant, mexican, cheese quesadilla
restaurant, mexican, cheese tamales
restaurant, mexican, refried beans
restaurant, mexican, soft taco with ground beef, cheese and lettuce
restaurant, mexican, spanish rice
rhubarb, frozen, cooked, with sugar
rhubarb, frozen, uncooked
rhubarb, raw
rhubarb, wild, leaves (alaska native)
rice and vermicelli mix, beef flavor, prepared with 80% margarine
rice and vermicelli mix, beef flavor, unprepared
rice and vermicelli mix, chicken flavor, prepared with 80% margarine
rice and vermicelli mix, chicken flavor, unprepared
rice and vermicelli mix, rice pilaf flavor, prepared with 80% margarine
rice and vermicelli mix, rice pilaf flavor, unprepared
rice and wheat cereal bar
rice bowl with chicken, frozen entree, prepared (includes fried, teriyaki, and sweet and sour varieties)
rice bran, crude
rice cake, cracker (include hain mini rice cakes)
rice crackers
rice flour, brown
rice flour, white, unenriched
rice mix, cheese flavor, dry mix, unprepared
rice mix, white and wild, flavored, unprepared
rice noodles, cooked
rice noodles, dry
rice, brown, long-grain, cooked
rice, brown, long-grain, raw
rice, brown, medium-grain, cooked
rice, brown, medium-grain, raw
rice, brown, parboiled, cooked, uncle bens
rice, brown, parboiled, dry, uncle ben's
rice, white, glutinous, unenriched, cooked
rice, white, glutinous, unenriched, uncooked
rice, white, long-grain, parboiled, enriched, cooked
rice, white, long-grain, parboiled, enriched, dry
rice, white, long-grain, parboiled, unenriched, cooked
rice, white, long-grain, parboiled, unenriched, dry
rice, white, long-grain, precooked or instant, enriched, dry
rice, white, long-grain, precooked or instant, enriched, prepared
rice, white, long-grain, regular, cooked, enriched, with salt
rice, white, long-grain, regular, cooked, unenriched, with salt
rice, white, long-grain, regular, enriched, cooked
rice, white, long-grain, regular, raw, enriched
rice, white, long-grain, regular, raw, unenriched
rice, white, long-grain, regular, unenriched, cooked without salt
rice, white, medium-grain, cooked, unenriched
rice, white, medium-grain, enriched, cooked
rice, white, medium-grain, raw, enriched
rice, white, medium-grain, raw, unenriched
rice, white, short-grain, cooked, unenriched
rice, white, short-grain, enriched, cooked
rice, white, short-grain, enriched, uncooked
rice, white, short-grain, raw, unenriched
rice, white, steamed, chinese restaurant
roast beef spread
roast beef, deli style, prepackaged, sliced
rolls, dinner, egg
rolls, dinner, oat bran
rolls, dinner, plain, commercially prepared (includes brown-and-serve)
rolls, dinner, plain, prepared from recipe, made with low fat (2%) milk
rolls, dinner, rye
rolls, dinner, sweet
rolls, dinner, wheat
rolls, dinner, whole-wheat
rolls, french
rolls, gluten-free, white, made with brown rice flour, tapioca starch, and potato starch
rolls, gluten-free, white, made with brown rice flour, tapioca starch, and sorghum flour
rolls, gluten-free, white, made with rice flour, rice starch, and corn starch
rolls, gluten-free, whole grain, made with tapioca starch and brown rice flour
rolls, hamburger or hot dog, wheat/cracked wheat
rolls, hamburger or hot dog, whole wheat
rolls, hamburger or hotdog, mixed-grain
rolls, hamburger or hotdog, plain
rolls, hamburger or hotdog, reduced-calorie
rolls, hamburger, whole grain white, calcium-fortified
rolls, hard (includes kaiser)
rolls, pumpernickel
rose hips, wild (northern plains indians)
rose-apples, raw
roselle, raw
rosemary, fresh
rowal, raw
ruby red grapefruit juice blend (grapefruit, grape, apple), ocean spray, bottled, with added vitamin c
rudi's, gluten-free bakery, original sandwich bread
ruffed grouse, breast meat, skinless, raw
rutabagas, cooked, boiled, drained, with salt
rutabagas, cooked, boiled, drained, without salt
rutabagas, raw
rye flour, dark
rye flour, light
rye flour, medium
rye grain
sage valley, gluten free vanilla sandwich cookies
salad dressing, bacon and tomato
salad dressing, blue or roquefort cheese dressing, commercial, regular
salad dressing, blue or roquefort cheese dressing, fat-free
salad dressing, blue or roquefort cheese dressing, light
salad dressing, blue or roquefort cheese, low calorie
salad dressing, buttermilk, lite
salad dressing, caesar dressing, regular
salad dressing, caesar, fat-free
salad dressing, caesar, low calorie
salad dressing, coleslaw
salad dressing, coleslaw dressing, reduced fat
salad dressing, french dressing, commercial, regular
salad dressing, french dressing, commercial, regular, without salt
salad dressing, french dressing, fat-free
salad dressing, french dressing, reduced calorie
salad dressing, french dressing, reduced fat
salad dressing, french dressing, reduced fat, without salt
salad dressing, french, cottonseed, oil, home recipe
salad dressing, french, home recipe
salad dressing, green goddess, regular
salad dressing, home recipe, vinegar and oil
salad dressing, honey mustard dressing, reduced calorie
salad dressing, honey mustard, regular
salad dressing, italian dressing, commercial, reduced fat
salad dressing, italian dressing, commercial, regular
salad dressing, italian dressing, commercial, regular, without salt
salad dressing, italian dressing, fat-free
salad dressing, italian dressing, reduced calorie
salad dressing, italian dressing, reduced fat, without salt
salad dressing, kraft mayo fat free mayonnaise dressing
salad dressing, kraft mayo light mayonnaise
salad dressing, kraft miracle whip free nonfat dressing
salad dressing, mayonnaise and mayonnaise-type, low calorie
salad dressing, mayonnaise type, regular, with salt
salad dressing, mayonnaise, imitation, milk cream
salad dressing, mayonnaise, imitation, soybean
salad dressing, mayonnaise, imitation, soybean without cholesterol
salad dressing, mayonnaise, light
salad dressing, mayonnaise, light, smart balance, omega plus light
salad dressing, mayonnaise, regular
salad dressing, mayonnaise, soybean and safflower oil, with salt
salad dressing, mayonnaise, soybean oil, without salt
salad dressing, mayonnaise-like, fat-free
salad dressing, mayonnaise-type, light
salad dressing, peppercorn dressing, commercial, regular
salad dressing, poppyseed, creamy
salad dressing, ranch dressing, fat-free
salad dressing, ranch dressing, reduced fat
salad dressing, ranch dressing, regular
salad dressing, russian dressing
salad dressing, russian dressing, low calorie
salad dressing, sesame seed dressing, regular
salad dressing, spray-style dressing, assorted flavors
salad dressing, sweet and sour
salad dressing, thousand island dressing, fat-free
salad dressing, thousand island dressing, reduced fat
salad dressing, thousand island, commercial, regular
salami, cooked, beef
salami, cooked, beef and pork
salami, cooked, turkey
salami, dry or hard, pork
salami, dry or hard, pork, beef
salami, italian, pork
salami, italian, pork and beef, dry, sliced, 50% less sodium
salami, pork, beef, less sodium
salisbury steak with gravy, frozen
salmon, red (sockeye), filets with skin, smoked (alaska native)
salmon, sockeye, canned, drained solids, without skin and bones
salmon, sockeye, canned, total can contents
salmonberries, raw (alaska native)
salsify, (vegetable oyster), raw
salsify, cooked, boiled, drained, with salt
salsify, cooked, boiled, drained, without salt
salt, table
sandwich spread, meatless
sandwich spread, pork, beef
sandwich spread, with chopped pickle, regular, unspecified oils
sapodilla, raw
sapote, mamey, raw
sauce, alfredo mix, dry
sauce, barbecue
sauce, barbecue, bull's-eye, original
sauce, barbecue, kc masterpiece, original
sauce, barbecue, kraft, original
sauce, barbecue, open pit, original
sauce, barbecue, sweet baby ray's, original
sauce, cheese sauce mix, dry
sauce, cheese, ready-to-serve
sauce, chili, peppers, hot, immature green, canned
sauce, cocktail, ready-to-serve
sauce, duck, ready-to-serve
sauce, enchilada, red, mild, ready to serve
sauce, fish, ready-to-serve
sauce, hoisin, ready-to-serve
sauce, homemade, white, medium
sauce, homemade, white, thick
sauce, homemade, white, thin
sauce, horseradish
sauce, hot chile, sriracha
sauce, hot chile, sriracha, cha! by texas pete
sauce, hot chile, sriracha, tuong ot sriracha
sauce, old el paso, enchilada, red, mild, ready to serve
sauce, oyster, ready-to-serve
sauce, pasta, spaghetti/marinara, ready-to-serve
sauce, pasta, spaghetti/marinara, ready-to-serve, low sodium
sauce, peanut, made from coconut, water, sugar, peanuts
sauce, peanut, made from peanut butter, water, soy sauce
sauce, peppers, hot, chili, mature red, canned
sauce, pesto, buitoni, pesto with basil, ready-to-serve, refrigerated
sauce, pesto, classico, basil pesto, ready-to-serve
sauce, pesto, mezzetta, napa valley bistro, basil pesto, ready-to-serve
sauce, pesto, ready-to-serve, refrigerated
sauce, pesto, ready-to-serve, shelf stable
sauce, pizza, canned, ready-to-serve
sauce, plum, ready-to-serve
sauce, ready-to-serve, pepper or hot
sauce, ready-to-serve, pepper, tabasco
sauce, salsa, ready-to-serve
sauce, salsa, verde, ready-to-serve
sauce, sofrito, prepared from recipe
sauce, steak, tomato based
sauce, sweet and sour, prepared-from-recipe
sauce, sweet and sour, ready-to-serve
sauce, tartar, ready-to-serve
sauce, teriyaki, ready-to-serve
sauce, teriyaki, ready-to-serve, reduced sodium
sauce, tomato chili sauce, bottled, with salt
sauce, white, thin, prepared-from-recipe, with butter
sauce, worcestershire
sauerkraut, canned, solids and liquids
sausage, berliner, pork, beef
sausage, chicken or turkey, italian style,  lower sodium
sausage, chicken, beef, pork, skinless, smoked
sausage, egg and cheese breakfast biscuit
sausage, italian, pork, cooked
sausage, italian, pork, raw
sausage, italian, sweet, links
sausage, italian, turkey, smoked
sausage, meatless
sausage, polish, beef with chicken, hot
sausage, polish, pork and beef, smoked
sausage, pork and beef, with cheddar cheese, smoked
sausage, pork, turkey, and beef, reduced sodium
sausage, smoked link sausage, pork and beef
sausage, summer, pork and beef, sticks, with cheddar cheese
sausage, turkey, breakfast links, mild
sausage, turkey, hot, smoked
sausage, vienna, canned, chicken, beef, pork
schar, gluten-free, classic white rolls
schar, gluten-free, wheat-free, classic white bread
schiff,tiger's milk bar
school lunch, chicken nuggets, whole grain breaded
school lunch, chicken patty, whole grain breaded
school lunch, pizza, big daddy's ls 16" 51% whole grain rolled edge cheese pizza, frozen
school lunch, pizza, big daddy's ls 16" 51% whole grain rolled edge turkey pepperoni pizza, frozen
school lunch, pizza, cheese topping, thick crust, whole grain, frozen, cooked
school lunch, pizza, cheese topping, thin crust, whole grain, frozen, cooked
school lunch, pizza, pepperoni topping, thick crust, whole grain, frozen, cooked
school lunch, pizza, pepperoni topping, thin crust, whole grain, frozen, cooked
school lunch, pizza, sausage topping, thick crust, whole grain, frozen, cooked
school lunch, pizza, sausage topping, thin crust, whole grain, frozen, cooked
school lunch, pizza, tony's breakfast pizza sausage, frozen
school lunch, pizza, tony's smartpizza whole grain 4x6 cheese pizza 50/50 cheese, frozen
school lunch, pizza, tony's smartpizza whole grain 4x6 pepperoni pizza 50/50 cheese, frozen
scrapple, pork
sea cucumber, yane (alaska native)
sea lion, steller, fat (alaska native)
sea lion, steller, heart (alaska native)
sea lion, steller, kidney (alaska native)
sea lion, steller, liver (alaska native)
sea lion, steller, meat (alaska native)
sea lion, steller, meat with fat (alaska native)
seal, bearded (oogruk), meat, dried (alaska native)
seal, bearded (oogruk), meat, dried, in oil (alaska native)
seal, bearded (oogruk), meat, low quadrant, raw (alaska native)
seal, bearded (oogruk), meat, partially dried (alaska native)
seal, bearded (oogruk), meat, raw (alaska native)
seal, ringed, liver (alaska native)
seal, ringed, meat (alaska native)
seasoning mix, dry, chili, original
seasoning mix, dry, sazon, coriander & annatto
seasoning mix, dry, taco, original
seaweed, agar, dried
seaweed, agar, raw
seaweed, canadian cultivated emi-tsunomata, dry
seaweed, canadian cultivated emi-tsunomata, rehydrated
seaweed, irishmoss, raw
seaweed, kelp, raw
seaweed, laver, raw
seaweed, spirulina, dried
seaweed, spirulina, raw
seaweed, wakame, raw
seeds, breadfruit seeds, boiled
seeds, breadfruit seeds, raw
seeds, breadfruit seeds, roasted
seeds, breadnut tree seeds, dried
seeds, breadnut tree seeds, raw
seeds, chia seeds, dried
seeds, cottonseed flour, low fat (glandless)
seeds, cottonseed flour, partially defatted (glandless)
seeds, cottonseed kernels, roasted (glandless)
seeds, cottonseed meal, partially defatted (glandless)
seeds, flaxseed
seeds, hemp seed, hulled
seeds, lotus seeds, dried
seeds, lotus seeds, raw
seeds, pumpkin and squash seed kernels, dried
seeds, pumpkin and squash seed kernels, roasted, with salt added
seeds, pumpkin and squash seed kernels, roasted, without salt
seeds, pumpkin and squash seeds, whole, roasted, with salt added
seeds, pumpkin and squash seeds, whole, roasted, without salt
seeds, safflower seed kernels, dried
seeds, safflower seed meal, partially defatted
seeds, sesame butter, paste
seeds, sesame butter, tahini, from raw and stone ground kernels
seeds, sesame butter, tahini, from roasted and toasted kernels (most common type)
seeds, sesame butter, tahini, from unroasted kernels (non-chemically removed seed coat)
seeds, sesame butter, tahini, type of kernels unspecified
seeds, sesame flour, high-fat
seeds, sesame flour, low-fat
seeds, sesame flour, partially defatted
seeds, sesame meal, partially defatted
seeds, sesame seed kernels, dried (decorticated)
seeds, sesame seed kernels, toasted, with salt added (decorticated)
seeds, sesame seed kernels, toasted, without salt added (decorticated)
seeds, sesame seeds, whole, dried
seeds, sesame seeds, whole, roasted and toasted
seeds, sisymbrium sp. seeds, whole, dried
seeds, sunflower seed butter, with salt added
seeds, sunflower seed butter, without salt
seeds, sunflower seed flour, partially defatted
seeds, sunflower seed kernels from shell, dry roasted, with salt added
seeds, sunflower seed kernels, dried
seeds, sunflower seed kernels, dry roasted, with salt added
seeds, sunflower seed kernels, dry roasted, without salt
seeds, sunflower seed kernels, oil roasted, with salt added
seeds, sunflower seed kernels, oil roasted, without salt
seeds, sunflower seed kernels, toasted, with salt added
seeds, sunflower seed kernels, toasted, without salt
seeds, watermelon seed kernels, dried
semolina, enriched
semolina, unenriched
sesbania flower, cooked, steamed, with salt
sesbania flower, cooked, steamed, without salt
sesbania flower, raw
shake, fast food, vanilla
shallots, freeze-dried
shallots, raw
sherbet, orange
shortening bread, soybean (hydrogenated) and cottonseed
shortening cake mix, soybean (hydrogenated) and cottonseed (hydrogenated)
shortening confectionery, coconut (hydrogenated) and or palm kernel (hydrogenated)
shortening frying (heavy duty), beef tallow and cottonseed
shortening frying (heavy duty), palm (hydrogenated)
shortening frying (heavy duty), soybean (hydrogenated), linoleic (less than 1%)
shortening household soybean (hydrogenated) and palm
shortening industrial, lard and vegetable oil
shortening industrial, soybean (hydrogenated) and cottonseed
shortening, confectionery, fractionated palm
shortening, household, lard and vegetable oil
shortening, household, soybean (partially hydrogenated)-cottonseed (partially hydrogenated)
shortening, industrial, soy (partially hydrogenated ) and corn for frying
shortening, industrial, soy (partially hydrogenated ) for baking and confections
shortening, industrial, soy (partially hydrogenated), pourable liquid fry shortening
shortening, multipurpose, soybean (hydrogenated) and palm (hydrogenated)
shortening, special purpose for baking, soybean (hydrogenated) palm and cottonseed
shortening, special purpose for cakes and frostings, soybean (hydrogenated)
shortening, vegetable, household, composite
side dishes, potato salad
silk banana-strawberry soy yogurt
silk black cherry soy yogurt
silk blueberry soy yogurt
silk chai, soymilk
silk chocolate, soymilk
silk coffee, soymilk
silk french vanilla creamer
silk hazelnut creamer
silk key lime soy yogurt
silk light chocolate, soymilk
silk light plain, soymilk
silk light vanilla, soymilk
silk mocha, soymilk
silk nog, soymilk
silk original creamer
silk peach soy yogurt
silk plain soy yogurt
silk plain, soymilk
silk plus fiber, soymilk
silk plus for bone health, soymilk
silk plus omega-3 dha, soymilk
silk raspberry soy yogurt
silk strawberry soy yogurt
silk unsweetened, soymilk
silk vanilla soy yogurt (family size)
silk vanilla soy yogurt (single serving size)
silk vanilla, soymilk
silk very vanilla, soymilk
smart soup, french lentil
smart soup, greek minestrone
smart soup, indian bean masala
smart soup, moroccan chick pea
smart soup, santa fe corn chowder
smart soup, thai coconut curry
smart soup, vietnamese carrot lemongrass
smelt, dried (alaska native)
smoked link sausage, pork
smoked link sausage, pork and beef, nonfat dry milk added
snack, balance, original bar
snack, mixed berry bar
snack, potato chips, made from dried potatoes, plain
snack, pretzel, hard chocolate coated
snacks, bagel chips, plain
snacks, banana chips
snacks, beef jerky, chopped and formed
snacks, beef sticks, smoked
snacks, brown rice chips
snacks, candy bits, yogurt covered with vitamin c
snacks, candy rolls, yogurt-covered, fruit flavored with high vitamin c
snacks, clif bar, mixed flavors
snacks, corn cakes
snacks, corn cakes, very low sodium
snacks, corn-based, extruded, chips, barbecue-flavor
snacks, corn-based, extruded, chips, barbecue-flavor, made with enriched masa flour
snacks, corn-based, extruded, chips, plain
snacks, corn-based, extruded, chips, unsalted
snacks, corn-based, extruded, cones, plain
snacks, corn-based, extruded, onion-flavor
snacks, corn-based, extruded, puffs or twists, cheese-flavor
snacks, corn-based, extruded, puffs or twists, cheese-flavor, unenriched
snacks, cornnuts, barbecue-flavor
snacks, crisped rice bar, almond
snacks, crisped rice bar, chocolate chip
snacks, farley candy, farley fruit snacks, with vitamins a, c, and e
snacks, fritolay, sunchips, multigrain snack, harvest cheddar flavor
snacks, fritolay, sunchips, multigrain snack, original flavor
snacks, fritolay, sunchips, multigrain, french onion flavor
snacks, fruit leather, pieces
snacks, fruit leather, pieces, with vitamin c
snacks, fruit leather, rolls
snacks, general mills, betty crocker fruit roll ups, berry flavored, with vitamin c
snacks, general mills, chex mix, traditional flavor
snacks, granola bar, chewy, reduced sugar, all flavors
snacks, granola bar, fruit-filled, nonfat
snacks, granola bar, general mills nature valley, sweet&salty nut, peanut
snacks, granola bar, general mills, nature valley, chewy trail mix
snacks, granola bar, general mills, nature valley, with yogurt coating
snacks, granola bar, kashi golean, chewy, mixed flavors
snacks, granola bar, kashi golean, crunchy, mixed flavors
snacks, granola bar, kashi tlc bar, chewy, mixed flavors
snacks, granola bar, kashi tlc bar, crunchy, mixed flavors
snacks, granola bar, quaker, chewy, 90 calorie bar
snacks, granola bar, quaker, dipps, all flavors
snacks, granola bar, with coconut, chocolate coated
snacks, granola bars, hard, almond
snacks, granola bars, hard, chocolate chip
snacks, granola bars, hard, peanut butter
snacks, granola bars, hard, plain
snacks, granola bars, quaker oatmeal to go, all flavors
snacks, granola bars, soft, almond, confectioners coating
snacks, granola bars, soft, coated, milk chocolate coating, chocolate chip
snacks, granola bars, soft, coated, milk chocolate coating, peanut butter
snacks, granola bars, soft, uncoated, chocolate chip
snacks, granola bars, soft, uncoated, chocolate chip, graham and marshmallow
snacks, granola bars, soft, uncoated, nut and raisin
snacks, granola bars, soft, uncoated, peanut butter
snacks, granola bars, soft, uncoated, peanut butter and chocolate chip
snacks, granola bars, soft, uncoated, plain
snacks, granola bars, soft, uncoated, raisin
snacks, granola bites, mixed flavors
snacks, kellogg's, nutri-grain cereal bars, fruit
snacks, kellogg, kellogg's low fat granola bar, crunchy almond/brown sugar
snacks, kellogg, kellogg's rice krispies treats squares
snacks, kraft, cornnuts, plain
snacks, m&m mars, combos snacks cheddar cheese pretzel
snacks, m&m mars, kudos whole grain bar, chocolate chip
snacks, m&m mars, kudos whole grain bar, m&m's milk chocolate
snacks, m&m mars, kudos whole grain bars, peanut butter
snacks, nutri-grain fruit and nut bar
snacks, oriental mix, rice-based
snacks, peas, roasted, wasabi-flavored
snacks, pita chips, salted
snacks, plantain chips, salted
snacks, popcorn, air-popped
snacks, popcorn, air-popped (unsalted)
snacks, popcorn, cakes
snacks, popcorn, caramel-coated, with peanuts
snacks, popcorn, caramel-coated, without peanuts
snacks, popcorn, cheese-flavor
snacks, popcorn, home-prepared, oil-popped, unsalted
snacks, popcorn, microwave, 94% fat free
snacks, popcorn, microwave, low fat
snacks, popcorn, microwave, regular (butter) flavor, made with partially hydrogenated oil
snacks, popcorn, oil-popped, microwave, regular flavor, no trans fat
snacks, popcorn, oil-popped, white popcorn, salt added
snacks, pork skins, barbecue-flavor
snacks, pork skins, plain
snacks, potato chips, barbecue-flavor
snacks, potato chips, cheese-flavor
snacks, potato chips, fat free, salted
snacks, potato chips, fat-free, made with olestra
snacks, potato chips, lightly salted
snacks, potato chips, made from dried potatoes (preformed), multigrain
snacks, potato chips, made from dried potatoes, cheese-flavor
snacks, potato chips, made from dried potatoes, fat-free, made with olestra
snacks, potato chips, made from dried potatoes, reduced fat
snacks, potato chips, made from dried potatoes, sour-cream and onion-flavor
snacks, potato chips, plain, made with partially hydrogenated soybean oil, salted
snacks, potato chips, plain, made with partially hydrogenated soybean oil, unsalted
snacks, potato chips, plain, salted
snacks, potato chips, plain, unsalted
snacks, potato chips, reduced fat
snacks, potato chips, sour-cream-and-onion-flavor
snacks, potato chips, white, restructured, baked
snacks, potato sticks
snacks, pretzels, gluten- free made with cornstarch and potato flour
snacks, pretzels, hard, confectioner's coating, chocolate-flavor
snacks, pretzels, hard, plain, made with enriched flour, unsalted
snacks, pretzels, hard, plain, made with unenriched flour, salted
snacks, pretzels, hard, plain, made with unenriched flour, unsalted
snacks, pretzels, hard, plain, salted
snacks, pretzels, hard, whole-wheat including both salted and unsalted
snacks, rice cakes, brown rice, buckwheat
snacks, rice cakes, brown rice, buckwheat, unsalted
snacks, rice cakes, brown rice, corn
snacks, rice cakes, brown rice, multigrain
snacks, rice cakes, brown rice, multigrain, unsalted
snacks, rice cakes, brown rice, plain, unsalted
snacks, rice cakes, brown rice, rye
snacks, rice cakes, brown rice, sesame seed
snacks, rice cakes, brown rice, sesame seed, unsalted
snacks, rice cracker brown rice, plain
snacks, sesame sticks, wheat-based, salted
snacks, sesame sticks, wheat-based, unsalted
snacks, shrimp cracker
snacks, soy chips or crisps, salted
snacks, sunkist, sunkist fruit roll, strawberry, with vitamins a, c, and e
snacks, sweet potato chips, unsalted
snacks, taro chips
snacks, tortilla chips, light (baked with less oil)
snacks, tortilla chips, low fat, made with olestra, nacho cheese
snacks, tortilla chips, low fat, unsalted
snacks, tortilla chips, nacho cheese
snacks, tortilla chips, nacho-flavor, made with enriched masa flour
snacks, tortilla chips, nacho-flavor, reduced fat
snacks, tortilla chips, plain, white corn, salted
snacks, tortilla chips, ranch-flavor
snacks, tortilla chips, taco-flavor
snacks, tortilla chips, unsalted, white corn
snacks, trail mix, regular
snacks, trail mix, regular, unsalted
snacks, trail mix, regular, with chocolate chips, salted nuts and seeds
snacks, trail mix, regular, with chocolate chips, unsalted nuts and seeds
snacks, trail mix, tropical
snacks, vegetable chips, hain celestial group, terra chips
snacks, vegetable chips, made from garden vegetables
snacks, yucca (cassava) chips, salted
sorghum flour, refined, unenriched
sorghum flour, whole-grain
sorghum grain
soup, bean & ham, canned, reduced sodium, prepared with water or ready-to-serve
soup, bean with bacon, condensed, single brand
soup, bean with frankfurters, canned, condensed
soup, bean with frankfurters, canned, prepared with equal volume water
soup, bean with ham, canned, chunky, ready-to-serve
soup, bean with pork, canned, condensed
soup, bean with pork, canned, prepared with equal volume water
soup, beef and mushroom, low sodium, chunk style
soup, beef and vegetables, canned, ready-to-serve
soup, beef and vegetables, reduced sodium, canned, ready-to-serve
soup, beef barley, ready to serve
soup, beef broth bouillon and consomme, canned, condensed
soup, beef broth or bouillon canned, ready-to-serve
soup, beef broth or bouillon, powder, dry
soup, beef broth or bouillon, powder, prepared with water
soup, beef broth, bouillon, consomme, prepared with equal volume water
soup, beef broth, cubed, dry
soup, beef broth, cubed, prepared with water
soup, beef broth, less/reduced sodium, ready to serve
soup, beef mushroom, canned, condensed
soup, beef mushroom, canned, prepared with equal volume water
soup, beef noodle, canned, condensed
soup, beef noodle, canned, prepared with equal volume water
soup, beef stroganoff, canned, chunky style, ready-to-serve
soup, beef with vegetables and barley, canned, condensed, single brand
soup, black bean, canned, condensed
soup, black bean, canned, prepared with equal volume water
soup, bouillon cubes and granules, low sodium, dry
soup, broccoli cheese, canned, condensed, commercial
soup, cheese, canned, condensed
soup, cheese, canned, prepared with equal volume milk
soup, cheese, canned, prepared with equal volume water
soup, chicken and vegetable, canned, ready-to-serve
soup, chicken broth cubes, dry
soup, chicken broth cubes, dry, prepared with water
soup, chicken broth or bouillon, dry
soup, chicken broth or bouillon, dry, prepared with water
soup, chicken broth, canned, condensed
soup, chicken broth, canned, prepared with equal volume water
soup, chicken broth, less/reduced sodium, ready to serve
soup, chicken broth, low sodium, canned
soup, chicken broth, ready-to-serve
soup, chicken corn chowder, chunky, ready-to-serve, single brand
soup, chicken gumbo, canned, condensed
soup, chicken gumbo, canned, prepared with equal volume water
soup, chicken mushroom chowder, chunky, ready-to-serve, single brand
soup, chicken mushroom, canned, condensed
soup, chicken mushroom, canned, prepared with equal volume water
soup, chicken noodle, canned, condensed
soup, chicken noodle, canned, prepared with equal volume water
soup, chicken noodle, dry, mix
soup, chicken noodle, dry, mix, prepared with water
soup, chicken noodle, low sodium, canned, prepared with equal volume water
soup, chicken noodle, reduced sodium, canned, ready-to-serve
soup, chicken rice, canned, chunky, ready-to-serve
soup, chicken vegetable with potato and cheese, chunky, ready-to-serve
soup, chicken vegetable, canned, condensed
soup, chicken vegetable, chunky, reduced fat, reduced sodium, ready-to-serve, single brand
soup, chicken with rice, canned, condensed
soup, chicken with rice, canned, prepared with equal volume water
soup, chicken with star-shaped pasta, canned, condensed, single brand
soup, chicken, canned, chunky, ready-to-serve
soup, chili beef, canned, condensed
soup, chili beef, canned, prepared with equal volume water
soup, chunky beef, canned, ready-to-serve
soup, chunky chicken noodle, canned, ready-to-serve
soup, chunky vegetable, canned, ready-to-serve
soup, chunky vegetable, reduced sodium, canned, ready-to-serve
soup, clam chowder, manhattan style, canned, chunky, ready-to-serve
soup, clam chowder, manhattan, canned, condensed
soup, clam chowder, manhattan, canned, prepared with equal volume water
soup, clam chowder, new england, canned, condensed
soup, clam chowder, new england, canned, prepared with equal volume low fat (2%) milk
soup, clam chowder, new england, canned, prepared with equal volume water
soup, clam chowder, new england, canned, ready-to-serve
soup, clam chowder, new england, reduced sodium, canned, ready-to-serve
soup, cream of asparagus, canned, condensed
soup, cream of asparagus, canned, prepared with equal volume milk
soup, cream of asparagus, canned, prepared with equal volume water
soup, cream of celery, canned, condensed
soup, cream of celery, canned, prepared with equal volume milk
soup, cream of celery, canned, prepared with equal volume water
soup, cream of chicken, canned, condensed
soup, cream of chicken, canned, condensed, reduced sodium
soup, cream of chicken, canned, condensed, single brand
soup, cream of chicken, canned, prepared with equal volume milk
soup, cream of chicken, canned, prepared with equal volume water
soup, cream of chicken, dry, mix, prepared with water
soup, cream of mushroom, canned, condensed
soup, cream of mushroom, canned, condensed, reduced sodium
soup, cream of mushroom, canned, prepared with equal volume low fat (2%) milk
soup, cream of mushroom, canned, prepared with equal volume water
soup, cream of mushroom, low sodium, ready-to-serve, canned
soup, cream of onion, canned, condensed
soup, cream of onion, canned, prepared with equal volume milk
soup, cream of onion, canned, prepared with equal volume water
soup, cream of potato, canned, condensed
soup, cream of potato, canned, prepared with equal volume milk
soup, cream of potato, canned, prepared with equal volume water
soup, cream of shrimp, canned, condensed
soup, cream of shrimp, canned, prepared with equal volume low fat (2%) milk
soup, cream of shrimp, canned, prepared with equal volume water
soup, cream of vegetable, dry, powder
soup, egg drop, chinese restaurant
soup, fish, homemade (alaska native)
soup, healthy choice chicken and rice soup, canned
soup, healthy choice chicken noodle soup, canned
soup, healthy choice garden vegetable soup, canned
soup, hot and sour, chinese restaurant
soup, lentil with ham, canned, ready-to-serve
soup, minestrone, canned, chunky, ready-to-serve
soup, minestrone, canned, condensed
soup, minestrone, canned, prepared with equal volume water
soup, minestrone, canned, reduced sodium, ready-to-serve
soup, mushroom barley, canned, condensed
soup, mushroom barley, canned, prepared with equal volume water
soup, mushroom with beef stock, canned, condensed
soup, mushroom with beef stock, canned, prepared with equal volume water
soup, onion, canned, condensed
soup, onion, dry, mix
soup, onion, dry, mix, prepared with water
soup, oyster stew, canned, condensed
soup, oyster stew, canned, prepared with equal volume milk
soup, oyster stew, canned, prepared with equal volume water
soup, pea, green, canned, condensed
soup, pea, green, canned, prepared with equal volume milk
soup, pea, green, canned, prepared with equal volume water
soup, pea, low sodium, prepared with equal volume water
soup, pea, split with ham, canned, chunky, ready-to-serve
soup, pea, split with ham, canned, condensed
soup, pea, split with ham, canned, prepared with equal volume water
soup, potato ham chowder, chunky, ready-to-serve, single brand
soup, progresso, beef barley, traditional, ready to serve
soup, ramen noodle, any flavor, dry
soup, ramen noodle, beef flavor, dry
soup, ramen noodle, chicken flavor, dry
soup, ramen noodle, dry, any flavor, reduced fat, reduced sodium
soup, shark fin, restaurant-prepared
soup, sirloin burger with vegetables, ready-to-serve, single brand
soup, split pea with ham and bacon, canned, condensed, single brand
soup, split pea with ham, chunky, reduced fat, reduced sodium, ready-to-serve, single brand
soup, stock, beef, home-prepared
soup, stock, chicken, home-prepared
soup, stock, fish, home-prepared
soup, swanson chicken broth 99% fat free
soup, swanson, beef broth, lower sodium
soup, swanson, vegetable broth
soup, tomato beef with noodle, canned, condensed
soup, tomato beef with noodle, canned, prepared with equal volume water
soup, tomato bisque, canned, condensed
soup, tomato bisque, canned, prepared with equal volume milk
soup, tomato bisque, canned, prepared with equal volume water
soup, tomato rice, canned, condensed
soup, tomato rice, canned, prepared with equal volume water
soup, tomato, canned, condensed
soup, tomato, canned, condensed, reduced sodium
soup, tomato, canned, prepared with equal volume low fat (2%) milk
soup, tomato, canned, prepared with equal volume water, commercial
soup, tomato, dry, mix, prepared with water
soup, tomato, low sodium, with water
soup, turkey noodle, canned, prepared with equal volume water
soup, turkey vegetable, canned, prepared with equal volume water
soup, turkey, chunky, canned, ready-to-serve
soup, vegetable beef, canned, condensed
soup, vegetable beef, canned, condensed, single brand
soup, vegetable beef, canned, prepared with equal volume water
soup, vegetable beef, microwavable, ready-to-serve, single brand
soup, vegetable broth, ready to serve
soup, vegetable chicken, canned, prepared with water, low sodium
soup, vegetable soup, condensed, low sodium, prepared with equal volume water
soup, vegetable with beef broth, canned, condensed
soup, vegetable with beef broth, canned, prepared with equal volume water
soup, vegetable, canned, low sodium, condensed
soup, vegetarian vegetable, canned, condensed
soup, vegetarian vegetable, canned, prepared with equal volume water
soup, wonton, chinese restaurant
sour cream, fat free
sour cream, imitation, cultured
sour cream, light
sour cream, reduced fat
sour dressing, non-butterfat, cultured, filled cream-type
sourdock, young leaves (alaska native)
soursop, raw
soy flour, defatted
soy flour, full-fat, raw
soy flour, full-fat, roasted
soy flour, low-fat
soy meal, defatted, raw
soy protein concentrate, produced by acid wash
soy protein concentrate, produced by alcohol extraction
soy protein isolate
soy protein isolate, potassium type
soy sauce made from hydrolyzed vegetable protein
soy sauce made from soy (tamari)
soy sauce made from soy and wheat (shoyu)
soy sauce made from soy and wheat (shoyu), low sodium
soy sauce, reduced sodium, made from hydrolyzed vegetable protein
soybean, curd cheese
soybeans, green, cooked, boiled, drained, with salt
soybeans, green, cooked, boiled, drained, without salt
soybeans, green, raw
soybeans, mature cooked, boiled, without salt
soybeans, mature seeds, cooked, boiled, with salt
soybeans, mature seeds, dry roasted
soybeans, mature seeds, raw
soybeans, mature seeds, roasted, no salt added
soybeans, mature seeds, roasted, salted
soybeans, mature seeds, sprouted, cooked, steamed
soybeans, mature seeds, sprouted, cooked, steamed, with salt
soybeans, mature seeds, sprouted, cooked, stir-fried
soybeans, mature seeds, sprouted, cooked, stir-fried, with salt
soybeans, mature seeds, sprouted, raw
soymilk (all flavors), enhanced
soymilk (all flavors), lowfat, with added calcium, vitamins a and d
soymilk (all flavors), nonfat, with added calcium, vitamins a and d
soymilk (all flavors), unsweetened, with added calcium, vitamins a and d
soymilk, chocolate and other flavors, light, with added calcium, vitamins a and d
soymilk, chocolate, nonfat, with added calcium, vitamins a and d
soymilk, chocolate, unfortified
soymilk, chocolate, with added calcium, vitamins a and d
soymilk, original and vanilla, light, unsweetened, with added calcium, vitamins a and d
soymilk, original and vanilla, light, with added calcium, vitamins a and d
soymilk, original and vanilla, unfortified
soymilk, original and vanilla, with added calcium, vitamins a and d
spaghetti with meat sauce, frozen entree
spaghetti, protein-fortified, cooked, enriched (n x 6.25)
spaghetti, protein-fortified, dry, enriched (n x 6.25)
spaghetti, spinach, cooked
spaghetti, spinach, dry
spaghetti, with meatballs in tomato sauce, canned
spaghettios, mini beef ravioli in meat sauce
spaghettios, spaghetti in tomato & cheese sauce
spaghettios, spaghettios  a to z's
spaghettios, spaghettios  with meatballs - easy open
spaghettios, spaghettios a to z's with meatballs
spaghettios, spaghettios in meat sauce
spaghettios, spaghettios original
spaghettios, spaghettios original, easy open
spaghettios, spaghettios plus calcium
spaghettios, spaghettios raviolios beef ravioli in meat sauce
spaghettios, spaghettios with meatballs
spaghettios, spaghettios with sliced franks
spanish rice mix, dry mix, prepared (with canola/vegetable oil blend or diced tomatoes and margarine)
spanish rice mix, dry mix, unprepared
spearmint, dried
spearmint, fresh
spelt, cooked
spelt, uncooked
spices, allspice, ground
spices, anise seed
spices, basil, dried
spices, bay leaf
spices, caraway seed
spices, cardamom
spices, celery seed
spices, chervil, dried
spices, chili powder
spices, cinnamon, ground
spices, cloves, ground
spices, coriander leaf, dried
spices, coriander seed
spices, cumin seed
spices, curry powder
spices, dill seed
spices, dill weed, dried
spices, fennel seed
spices, fenugreek seed
spices, garlic powder
spices, ginger, ground
spices, mace, ground
spices, marjoram, dried
spices, mustard seed, ground
spices, nutmeg, ground
spices, onion powder
spices, oregano, dried
spices, paprika
spices, parsley, dried
spices, pepper, black
spices, pepper, red or cayenne
spices, pepper, white
spices, poppy seed
spices, poultry seasoning
spices, pumpkin pie spice
spices, rosemary, dried
spices, saffron
spices, sage, ground
spices, savory, ground
spices, tarragon, dried
spices, thyme, dried
spices, turmeric, ground
spinach souffle
spinach, canned, no salt added, solids and liquids
spinach, canned, regular pack, drained solids
spinach, canned, regular pack, solids and liquids
spinach, cooked, boiled, drained, with salt
spinach, cooked, boiled, drained, without salt
spinach, frozen, chopped or leaf, cooked, boiled, drained, with salt
spinach, frozen, chopped or leaf, cooked, boiled, drained, without salt
spinach, frozen, chopped or leaf, unprepared
spinach, raw
split pea soup, canned, reduced sodium, prepared with water or ready-to serve
split pea with ham soup, canned, reduced sodium, prepared with water or ready-to-serve
squab, (pigeon), light meat without skin, raw
squab, (pigeon), meat and skin, raw
squab, (pigeon), meat only, raw
squash, indian, cooked, boiled (navajo)
squash, indian, raw (navajo)
squash, summer, all varieties, cooked, boiled, drained, with salt
squash, summer, all varieties, cooked, boiled, drained, without salt
squash, summer, all varieties, raw
squash, summer, crookneck and straightneck, canned, drained, solid, without salt
squash, summer, crookneck and straightneck, cooked, boiled, drained, with salt
squash, summer, crookneck and straightneck, cooked, boiled, drained, without salt
squash, summer, crookneck and straightneck, frozen, cooked, boiled, drained, with salt
squash, summer, crookneck and straightneck, frozen, cooked, boiled, drained, without salt
squash, summer, crookneck and straightneck, frozen, unprepared
squash, summer, crookneck and straightneck, raw
squash, summer, scallop, cooked, boiled, drained, with salt
squash, summer, scallop, cooked, boiled, drained, without salt
squash, summer, scallop, raw
squash, summer, zucchini, includes skin, cooked, boiled, drained, with salt
squash, summer, zucchini, includes skin, cooked, boiled, drained, without salt
squash, summer, zucchini, includes skin, frozen, cooked, boiled, drained, with salt
squash, summer, zucchini, includes skin, frozen, cooked, boiled, drained, without salt
squash, summer, zucchini, includes skin, frozen, unprepared
squash, summer, zucchini, includes skin, raw
squash, summer, zucchini, italian style, canned
squash, winter, acorn, cooked, baked, with salt
squash, winter, acorn, cooked, baked, without salt
squash, winter, acorn, cooked, boiled, mashed, with salt
squash, winter, acorn, cooked, boiled, mashed, without salt
squash, winter, acorn, raw
squash, winter, all varieties, cooked, baked, with salt
squash, winter, all varieties, cooked, baked, without salt
squash, winter, all varieties, raw
squash, winter, butternut, cooked, baked, with salt
squash, winter, butternut, cooked, baked, without salt
squash, winter, butternut, frozen, cooked, boiled, with salt
squash, winter, butternut, frozen, cooked, boiled, without salt
squash, winter, butternut, frozen, unprepared
squash, winter, butternut, raw
squash, winter, hubbard, baked, with salt
squash, winter, hubbard, baked, without salt
squash, winter, hubbard, cooked, boiled, mashed, with salt
squash, winter, hubbard, cooked, boiled, mashed, without salt
squash, winter, hubbard, raw
squash, winter, spaghetti, cooked, boiled, drained, or baked, with salt
squash, winter, spaghetti, cooked, boiled, drained, or baked, without salt
squash, winter, spaghetti, raw
squash, zucchini, baby, raw
squirrel, ground, meat (alaska native)
steelhead trout, boiled, canned (alaska native)
steelhead trout, dried, flesh (shoshone bannock)
stew, dumpling with mutton (navajo)
stew, hominy with mutton (navajo)
stew, moose (alaska native)
stew, mutton, corn, squash (navajo)
stew, pinto bean and hominy, badufsuki (hopi)
stew, steamed corn (navajo)
stew/soup, caribou (alaska native)
stinging nettles, blanched (northern plains indians)
strawberries, canned, heavy syrup pack, solids and liquids
strawberries, frozen, sweetened, sliced
strawberries, frozen, sweetened, whole
strawberries, frozen, unsweetened
strawberries, raw
strawberry-flavor beverage mix, powder
strudel, apple
subway, b.l.t. sub on white bread with bacon, lettuce and tomato
subway, black forest ham sub on white bread with lettuce and tomato
subway, cold cut sub on white bread with lettuce and tomato
subway, meatball marinara sub on white bread (no toppings)
subway, oven roasted chicken sub on white bread with lettuce and tomato
subway, roast beef sub on white bread with lettuce and tomato
subway, steak & cheese sub on white bread with american cheese, lettuce and tomato
subway, subway club sub on white bread with lettuce and tomato
subway, sweet onion chicken teriyaki sub on white bread with lettuce, tomato and sweet onion sauce
subway, tuna sub on white bread with lettuce and tomato
subway, turkey breast sub on white bread with lettuce and tomato
succotash, (corn and limas), canned, with cream style corn
succotash, (corn and limas), canned, with whole kernel corn, solids and liquids
succotash, (corn and limas), cooked, boiled, drained, with salt
succotash, (corn and limas), cooked, boiled, drained, without salt
succotash, (corn and limas), frozen, cooked, boiled, drained, with salt
succotash, (corn and limas), frozen, cooked, boiled, drained, without salt
succotash, (corn and limas), frozen, unprepared
succotash, (corn and limas), raw
sugar, turbinado
sugar-apples, (sweetsop), raw
sugars, brown
sugars, granulated
sugars, maple
sugars, powdered
sunshine, cheez-it, 100 calorie right bites, extra cheesy party mix
sunshine, cheez-it, 100 calorie right bites, reduced fat
sunshine, cheez-it, asiago crackers
sunshine, cheez-it, baby swiss crackers
sunshine, cheez-it, big crackers
sunshine, cheez-it, cheddar jack crackers
sunshine, cheez-it, colby crackers
sunshine, cheez-it, crackers (made with whole grain)
sunshine, cheez-it, duoz sharp cheddar parmesan crackers
sunshine, cheez-it, duoz smoked cheddar monterey jack crackers
sunshine, cheez-it, hot & spicy crackers
sunshine, cheez-it, italian four cheese crackers
sunshine, cheez-it, mozzarella crackers
sunshine, cheez-it, original crackers
sunshine, cheez-it, parmesan garlic crackers
sunshine, cheez-it, pepper jack crackers
sunshine, cheez-it, reduced fat crackers
sunshine, cheez-it, scrabble jr. crackers
sunshine, cheez-it, snack mix
sunshine, cheez-it, snack mix, white cheddar
sunshine, cheez-it, white cheddar, reduced fat crackers
sunshine, gripz, cheez-it crackers
sunshine, gripz, cheez-it mixx and cheesy pizza crackers
sunshine, krispy, soup & oyster crackers (large)
supper bakes meal kits, cheesy chicken with pasta (chicken not included)
supper bakes meal kits, creamy stroganoff sauce with pasta
supper bakes meal kits, garlic chicken with pasta (chicken not included)
supper bakes meal kits, herb chicken with rice (chicken not included)
supper bakes meal kits, lemon chicken with herb rice (chicken not included)
supper bakes meal kits, savory pork chops with herb stuffing (pork chop not included)
supper bakes meal kits, southwestern-style chicken w/rice (chicken not included)
supper bakes meal kits, traditional roast chicken with stuffing (chicken not included)
swamp cabbage (skunk  cabbage), cooked, boiled, drained, without salt
swamp cabbage (skunk cabbage), cooked, boiled, drained, with salt
swamp cabbage, (skunk cabbage), raw
swanson broth, certified organic vegetable broth
swanson, chicken a la king
swanson, chicken and dumplings
sweet potato leaves, cooked, steamed, with salt
sweet potato leaves, cooked, steamed, without salt
sweet potato leaves, raw
sweet potato puffs, frozen, unprepared
sweet potato, canned, mashed
sweet potato, canned, syrup pack, drained solids
sweet potato, canned, syrup pack, solids and liquids
sweet potato, canned, vacuum pack
sweet potato, cooked, baked in skin, flesh, with salt
sweet potato, cooked, baked in skin, flesh, without salt
sweet potato, cooked, boiled, without skin
sweet potato, cooked, boiled, without skin, with salt
sweet potato, cooked, candied, home-prepared
sweet potato, frozen, cooked, baked, with salt
sweet potato, frozen, cooked, baked, without salt
sweet potato, frozen, unprepared
sweet potato, raw, unprepared
sweet potatoes, french fried, crosscut, frozen, unprepared
sweet potatoes, french fried, frozen as packaged, salt added in processing
sweet rolls, cheese
sweet rolls, cinnamon, commercially prepared with raisins
sweet rolls, cinnamon, refrigerated dough with frosting
sweet rolls, cinnamon, refrigerated dough with frosting, baked
sweetener, herbal extract powder from stevia leaf
sweetener, syrup, agave
sweeteners, for baking, brown, contains sugar and sucralose
sweeteners, for baking, contains sugar and sucralose
sweeteners, sugar substitute, granulated, brown
sweeteners, tabletop, aspartame, equal, packets
sweeteners, tabletop, fructose, dry, powder
sweeteners, tabletop, fructose, liquid
sweeteners, tabletop, saccharin (sodium saccharin)
sweeteners, tabletop, sucralose, splenda packets
swisswurst, pork and beef, with swiss cheese, smoked
syrup, cane
syrup, fruit flavored
syrup, maple, canadian
syrup, nestle, chocolate
syrups, chocolate, fudge-type
syrups, chocolate, hershey's genuine chocolate flavored lite syrup
syrups, chocolate, hershey's sugar free, genuine chocolate flavored, lite syrup
syrups, corn, dark
syrups, corn, high-fructose
syrups, corn, light
syrups, grenadine
syrups, malt
syrups, maple
syrups, sorghum
syrups, sugar free
syrups, table blends, cane and 15% maple
syrups, table blends, corn, refiner, and sugar
syrups, table blends, pancake
syrups, table blends, pancake, reduced-calorie
syrups, table blends, pancake, with 2% maple
syrups, table blends, pancake, with 2% maple, with added potassium
syrups, table blends, pancake, with butter
t.g.i. friday's, chicken fingers
t.g.i. friday's, chicken fingers, from kids' menu
t.g.i. friday's, classic sirloin steak (10 oz)
t.g.i. friday's, french fries
t.g.i. friday's, friday's shrimp, breaded
t.g.i. friday's, fried mozzarella
t.g.i. friday's, macaroni & cheese, from kid's menu
taco bell, bean burrito
taco bell, burrito supreme with beef
taco bell, burrito supreme with chicken
taco bell, burrito supreme with steak
taco bell, nachos
taco bell, nachos supreme
taco bell, original taco with beef, cheese and lettuce
taco bell, soft taco with beef, cheese and lettuce
taco bell, soft taco with chicken, cheese and lettuce
taco bell, soft taco with steak
taco bell, taco salad
taco shells, baked
taco shells, baked, without added salt
tamales (navajo)
tamales, masa and pork filling (hopi)
tamarind nectar, canned
tamarinds, raw
tangerine juice, canned, sweetened
tangerine juice, raw
tangerines, (mandarin oranges), canned, juice pack
tangerines, (mandarin oranges), canned, juice pack, drained
tangerines, (mandarin oranges), canned, light syrup pack
tangerines, (mandarin oranges), raw
tapioca, pearl, dry
taquitos, frozen, beef and cheese, oven-heated
taquitos, frozen, chicken and cheese, oven-heated
taro leaves, cooked, steamed, without salt
taro leaves, raw
taro shoots, cooked, without salt
taro shoots, raw
taro, cooked, with salt
taro, cooked, without salt
taro, leaves, cooked, steamed, with salt
taro, raw
taro, shoots, cooked, with salt
taro, tahitian, cooked, with salt
taro, tahitian, cooked, without salt
taro, tahitian, raw
tea, herbal, brewed, hohoysi (hopi)
tea, tundra, herb and laborador combination (alaska native)
teff, cooked
teff, uncooked
tempeh
tempeh, cooked
tennis bread, plain (apache)
thuringer, cervelat, summer sausage, beef, pork
thyme, fresh
toaster pastries, brown-sugar-cinnamon
toaster pastries, fruit (includes apple, blueberry, cherry, strawberry)
toaster pastries, fruit, frosted (include apples, blueberry, cherry, strawberry)
toaster pastries, fruit, toasted (include apple, blueberry, cherry, strawberry)
toaster pastries, kellogg, kellogg's low fat pop tarts, frosted brown sugar cinnamon
toaster pastries, kellogg, kellogg's low fat pop tarts, frosted strawberry
toaster pastries, kellogg, kellogg's pop tarts, blueberry
toaster pastries, kellogg, kellogg's pop tarts, brown sugar cinnamon
toaster pastries, kellogg, kellogg's pop tarts, frosted blueberry
toaster pastries, kellogg, kellogg's pop tarts, frosted brown sugar cinnamon
toaster pastries, kellogg, kellogg's pop tarts, frosted cherry
toaster pastries, kellogg, kellogg's pop tarts, frosted chocolate fudge
toaster pastries, kellogg, kellogg's pop tarts, frosted raspberry
toaster pastries, kellogg, kellogg's pop tarts, frosted strawberry
toaster pastries, kellogg, kellogg's pop tarts, frosted wild berry
toaster pastries, kellogg, kellogg's pop tarts, s'mores
toaster pastries, kellogg, kellogg's pop tarts, strawberry
toddler formula, mead johnson, enfagrow premium (formerly enfamil, lipil, next step), ready-to-feed
toddler formula, mead johnson, enfagrow, premium (formerly enfamil, lipil, next step), powder
tofu yogurt
tofu, dried-frozen (koyadofu)
tofu, dried-frozen (koyadofu), prepared with calcium sulfate
tofu, extra firm, prepared with nigari
tofu, firm, prepared with calcium sulfate and magnesium chloride (nigari)
tofu, fried
tofu, fried, prepared with calcium sulfate
tofu, hard, prepared with nigari
tofu, raw, firm, prepared with calcium sulfate
tofu, raw, regular, prepared with calcium sulfate
tofu, salted and fermented (fuyu)
tofu, salted and fermented (fuyu), prepared with calcium sulfate
tofu, soft, prepared with calcium sulfate and magnesium chloride (nigari)
tomatillos, raw
tomato and vegetable juice, low sodium
tomato juice, canned, with salt added
tomato juice, canned, without salt added
tomato powder
tomato products, canned, paste, without salt added
tomato products, canned, puree, with salt added
tomato products, canned, puree, without salt added
tomato products, canned, sauce
tomato products, canned, sauce, spanish style
tomato products, canned, sauce, with herbs and cheese
tomato products, canned, sauce, with mushrooms
tomato products, canned, sauce, with onions
tomato products, canned, sauce, with onions, green peppers, and celery
tomato products, canned, sauce, with tomato tidbits
tomato sauce, canned, no salt added
tomatoes, crushed, canned
tomatoes, green, raw
tomatoes, orange, raw
tomatoes, red, ripe, canned, packed in tomato juice
tomatoes, red, ripe, canned, packed in tomato juice, no salt added
tomatoes, red, ripe, canned, stewed
tomatoes, red, ripe, canned, with green chilies
tomatoes, red, ripe, cooked
tomatoes, red, ripe, cooked, stewed
tomatoes, red, ripe, cooked, with salt
tomatoes, red, ripe, raw, year round average
tomatoes, sun-dried
tomatoes, sun-dried, packed in oil, drained
tomatoes, yellow, raw
topping, smucker's magic shell
toppings, butterscotch or caramel
toppings, marshmallow cream
toppings, nuts in syrup
toppings, pineapple
toppings, strawberry
tortellini, pasta with cheese filling, fresh-refrigerated, as purchased
tortilla chips, low fat, baked without fat
tortilla chips, yellow, plain, salted
tortilla, blue corn, sakwavikaviki (hopi)
tortilla, includes plain and from mutton sandwich (navajo)
tortillas, ready-to-bake or -fry, corn
tortillas, ready-to-bake or -fry, corn, without added salt
tortillas, ready-to-bake or -fry, flour, refrigerated
tortillas, ready-to-bake or -fry, flour, shelf stable
tortillas, ready-to-bake or -fry, flour, without added calcium
tortillas, ready-to-bake or -fry, whole wheat
tostada shells, corn
tree fern, cooked, with salt
tree fern, cooked, without salt
triticale
triticale flour, whole-grain
turkey and gravy, frozen
turkey and pork sausage, fresh, bulk, patty or link, cooked
turkey bacon, microwaved
turkey bacon, unprepared
turkey breast, low salt, prepackaged or deli, luncheon meat
turkey breast, pre-basted, meat and skin, cooked, roasted
turkey breast, sliced, prepackaged
turkey from whole, dark meat, meat only, raw
turkey from whole, light meat, meat and skin, cooked, roasted
turkey from whole, light meat, meat and skin, raw
turkey from whole, light meat, meat and skin, with added solution, cooked, roasted
turkey from whole, light meat, meat and skin, with added solution, raw
turkey from whole, light meat, meat only, with added solution, cooked, roasted
turkey from whole, light meat, meat only, with added solution, raw
turkey from whole, light meat, raw
turkey from whole, neck, meat only, cooked, simmered
turkey from whole, neck, meat only, raw
turkey ham, sliced, extra lean, prepackaged or deli-sliced
turkey pot pie, frozen entree
turkey roast, boneless, frozen, seasoned, light and dark meat, raw
turkey sausage, fresh, cooked
turkey sausage, fresh, raw
turkey sausage, reduced fat, brown and serve, cooked (include butterball breakfast links turkey sausage)
turkey sticks, breaded, battered, fried
turkey thigh, pre-basted, meat and skin, cooked, roasted
turkey, all classes, back, meat and skin, cooked, roasted
turkey, all classes, breast, meat and skin, cooked, roasted
turkey, all classes, breast, meat and skin, raw
turkey, all classes, leg, meat and skin, cooked, roasted
turkey, all classes, leg, meat and skin, raw
turkey, all classes, light meat, cooked, roasted
turkey, all classes, wing, meat and skin, cooked, roasted
turkey, all classes, wing, meat and skin, raw
turkey, back from whole bird, meat only, raw
turkey, back, from whole bird, meat and skin, with added solution, raw
turkey, back, from whole bird, meat and skin, with added solution, roasted
turkey, back, from whole bird, meat only, roasted
turkey, back, from whole bird, meat only, with added solution, raw
turkey, back, from whole bird, meat only, with added solution, roasted
turkey, breast, from whole bird, meat only, raw
turkey, breast, from whole bird, meat only, roasted
turkey, breast, from whole bird, meat only, with added solution, raw
turkey, breast, from whole bird, meat only, with added solution, roasted
turkey, breast, smoked, lemon pepper flavor, 97% fat-free
turkey, canned, meat only, with broth
turkey, dark meat from whole, meat and skin, cooked, roasted
turkey, dark meat from whole, meat and skin, with added solution, cooked, roasted
turkey, dark meat from whole, meat and skin, with added solution, raw
turkey, dark meat from whole, meat only, with added solution, raw
turkey, dark meat, meat and skin, raw
turkey, dark meat, meat only, with added solution, cooked, roasted
turkey, diced, light and dark meat, seasoned
turkey, drumstick, from whole bird, meat only, raw
turkey, drumstick, from whole bird, meat only, roasted
turkey, drumstick, from whole bird, meat only, with added solution, raw
turkey, drumstick, from whole bird, meat only, with added solution, roasted
turkey, drumstick, smoked, cooked, with skin, bone removed
turkey, from whole, dark meat, cooked, roasted
turkey, fryer-roasters, meat and skin, cooked, roasted
turkey, gizzard, all classes, cooked, simmered
turkey, gizzard, all classes, raw
turkey, heart, all classes, cooked, simmered
turkey, heart, all classes, raw
turkey, light or dark meat, smoked, cooked, skin and bone removed
turkey, light or dark meat, smoked, cooked, with skin, bone removed
turkey, liver, all classes, cooked, simmered
turkey, liver, all classes, raw
turkey, mechanically deboned, from turkey frames, raw
turkey, pork, and beef sausage, low fat, smoked
turkey, retail parts, breast, meat and skin, cooked, roasted
turkey, retail parts, breast, meat and skin, raw
turkey, retail parts, breast, meat and skin, with added solution, raw
turkey, retail parts, breast, meat only, cooked, roasted
turkey, retail parts, breast, meat only, raw
turkey, retail parts, breast, meat only, with added solution, cooked, roasted
turkey, retail parts, breast, meat only, with added solution, raw
turkey, retail parts, drumstick, meat and skin, cooked, roasted
turkey, retail parts, drumstick, meat and skin, raw
turkey, retail parts, drumstick, meat only, cooked, roasted
turkey, retail parts, drumstick, meat only, raw
turkey, retail parts, thigh, meat and skin, cooked, roasted
turkey, retail parts, thigh, meat and skin, raw
turkey, retail parts, thigh, meat only, cooked, roasted
turkey, retail parts, thigh, meat only, raw
turkey, retail parts, wing, meat and skin, cooked, roasted
turkey, retail parts, wing, meat and skin, raw
turkey, retail parts, wing, meat only, cooked, roasted
turkey, retail parts, wing, meat only, raw
turkey, skin from whole (light and dark), roasted
turkey, skin from whole (light and dark), with added solution, raw
turkey, skin from whole, (light and dark), raw
turkey, skin from whole, (light and dark), with added solution, roasted
turkey, skin, from retail parts, from dark meat, cooked, roasted
turkey, skin, from retail parts, from dark meat, raw
turkey, stuffing, mashed potatoes w/gravy, assorted vegetables, frozen, microwaved
turkey, thigh, from whole bird, meat only, raw
turkey, thigh, from whole bird, meat only, roasted
turkey, thigh, from whole bird, meat only, with added solution, raw
turkey, thigh, from whole bird, meat only, with added solution, roasted
turkey, white, rotisserie, deli cut
turkey, whole, giblets, cooked, simmered
turkey, whole, giblets, raw
turkey, whole, meat and skin, cooked, roasted
turkey, whole, meat and skin, raw
turkey, whole, meat and skin, with added solution, raw
turkey, whole, meat and skin, with added solution, roasted
turkey, whole, meat only, cooked, roasted
turkey, whole, meat only, raw
turkey, whole, meat only, with added solution, raw
turkey, whole, meat only, with added solution, roasted
turkey, wing, from whole bird, meat only, raw
turkey, wing, from whole bird, meat only, roasted
turkey, wing, from whole bird, meat only, with added solution, raw
turkey, wing, from whole bird, meat only, with added solution, roasted
turkey, wing, smoked, cooked, with skin, bone removed
turkey, young hen, skin only, cooked, roasted
turnip greens and turnips, frozen, cooked, boiled, drained, with salt
turnip greens and turnips, frozen, cooked, boiled, drained, without salt
turnip greens and turnips, frozen, unprepared
turnip greens, canned, no salt added
turnip greens, canned, solids and liquids
turnip greens, cooked, boiled, drained, with salt
turnip greens, cooked, boiled, drained, without salt
turnip greens, frozen, cooked, boiled, drained, with salt
turnip greens, frozen, cooked, boiled, drained, without salt
turnip greens, frozen, unprepared
turnip greens, raw
turnips, cooked, boiled, drained, with salt
turnips, cooked, boiled, drained, without salt
turnips, frozen, cooked, boiled, drained, with salt
turnips, frozen, cooked, boiled, drained, without salt
turnips, frozen, unprepared
turnips, raw
turnover, cheese-filled, tomato-based sauce, frozen, unprepared
turnover, chicken- or turkey-, and vegetable-filled, reduced fat, frozen
turnover, filled with egg, meat and cheese, frozen
turnover, meat- and cheese-filled, tomato-based sauce, reduced fat, frozen
turtle, green, raw
udi's, gluten free, classic french dinner rolls
udi's, gluten free, soft & delicious white sandwich bread
udi's, gluten free, soft & hearty whole grain bread
udi's, gluten free, whole grain dinner rolls
usda commodity chicken, canned, meat only, drained
usda commodity food, oil, vegetable, low saturated fat
usda commodity food, oil, vegetable, soybean, refined
usda commodity peaches, canned, light syrup, drained
usda commodity pears, canned, juice pack, drained
usda commodity pears, canned, light syrup, drained
usda commodity, bakery, flour mix
usda commodity, bakery, flour mix low-fat
usda commodity, beef patties with vpp, frozen, cooked
usda commodity, beef patties with vpp, frozen, raw
usda commodity, beef, canned
usda commodity, beef, ground bulk/coarse ground, frozen, cooked
usda commodity, beef, ground, bulk/coarse ground, frozen, raw
usda commodity, beef, patties (100%), frozen, cooked
usda commodity, beef, patties (100%), frozen, raw
usda commodity, cheese, cheddar, reduced fat
usda commodity, chicken fajita strips, frozen
usda commodity, chicken, canned, meat only, with broth
usda commodity, chicken, canned, meat only, with water
usda commodity, luncheon meat, canned
usda commodity, mixed fruit (peaches, pears, grapes), canned, light syrup, drained
usda commodity, mixed fruit (peaches, pears, grapes), canned, light syrup, solids and liquids
usda commodity, peanut butter, smooth
usda commodity, pork sausage, bulk/links/patties, frozen, raw
usda commodity, pork, canned
usda commodity, pork, cured, ham, boneless, cooked, heated
usda commodity, pork, cured, ham, boneless, cooked, unheated
usda commodity, pork, ground, fine/coarse, frozen, cooked
usda commodity, pork, ground, fine/coarse, frozen, raw
usda commodity, pork, sausage, bulk/links/patties, frozen, cooked
usda commodity, potato wedges, frozen
usda commodity, salmon nuggets, breaded, frozen, heated
usda commodity, salmon nuggets, cooked as purchased, unheated
usda commodity, salsa
usda commodity, spaghetti sauce, meatless, canned
usda commodity, turkey ham, dark meat, smoked, frozen
usda commodity, turkey taco meat, frozen, cooked
van's, gluten free, totally original pancakes
van's, gluten free, totally original waffles
van's, the perfect 10, crispy six whole grain + four seed baked crackers, gluten free
vanilla extract
vanilla extract, imitation, alcohol
vanilla extract, imitation, no alcohol
veal, australian, rib, rib roast, separable lean and fat, raw
veal, australian, rib, rib roast, separable lean only, raw
veal, australian, separable fat, raw
veal, australian, shank, fore, bone-in, separable lean and fat, raw
veal, australian, shank, fore, bone-in, separable lean only, raw
veal, australian, shank, hind, bone-in, separable lean and fat
veal, australian, shank, hind, bone-in, separable lean only, raw
veal, breast, plate half, boneless, separable lean and fat, cooked, braised
veal, breast, point half, boneless, separable lean and fat, cooked, braised
veal, breast, separable fat, cooked
veal, breast, whole, boneless, separable lean and fat, cooked, braised
veal, breast, whole, boneless, separable lean and fat, raw
veal, breast, whole, boneless, separable lean only, cooked, braised
veal, composite of trimmed retail cuts, separable fat, cooked
veal, composite of trimmed retail cuts, separable fat, raw
veal, composite of trimmed retail cuts, separable lean and fat, cooked
veal, composite of trimmed retail cuts, separable lean and fat, raw
veal, composite of trimmed retail cuts, separable lean only, cooked
veal, composite of trimmed retail cuts, separable lean only, raw
veal, cubed for stew (leg and shoulder), separable lean only, cooked, braised
veal, cubed for stew (leg and shoulder), separable lean only, raw
veal, external fat only, cooked
veal, external fat only, raw
veal, foreshank, osso buco, separable lean and fat, cooked, braised
veal, foreshank, osso buco, separable lean only, cooked, braised
veal, ground, cooked, broiled
veal, ground, cooked, pan-fried
veal, ground, raw
veal, leg (top round), separable lean and fat, cooked, braised
veal, leg (top round), separable lean and fat, cooked, pan-fried, breaded
veal, leg (top round), separable lean and fat, cooked, pan-fried, not breaded
veal, leg (top round), separable lean and fat, cooked, roasted
veal, leg (top round), separable lean and fat, raw
veal, leg (top round), separable lean only, cooked, braised
veal, leg (top round), separable lean only, cooked, pan-fried, breaded
veal, leg (top round), separable lean only, cooked, pan-fried, not breaded
veal, leg (top round), separable lean only, cooked, roasted
veal, leg (top round), separable lean only, raw
veal, leg, top round, cap off, cutlet, boneless, cooked, grilled
veal, leg, top round, cap off, cutlet, boneless, raw
veal, loin, chop, separable lean and fat, cooked, grilled
veal, loin, chop, separable lean only, cooked, grilled
veal, loin, separable lean and fat, cooked, braised
veal, loin, separable lean and fat, cooked, roasted
veal, loin, separable lean and fat, raw
veal, loin, separable lean only, cooked, braised
veal, loin, separable lean only, cooked, roasted
veal, loin, separable lean only, raw
veal, rib, separable lean and fat, cooked, braised
veal, rib, separable lean and fat, cooked, roasted
veal, rib, separable lean and fat, raw
veal, rib, separable lean only, cooked, braised
veal, rib, separable lean only, cooked, roasted
veal, rib, separable lean only, raw
veal, seam fat only, cooked
veal, seam fat only, raw
veal, shank (fore and hind), separable lean and fat, cooked, braised
veal, shank (fore and hind), separable lean and fat, raw
veal, shank (fore and hind), separable lean only, cooked, braised
veal, shank (fore and hind), separable lean only, raw
veal, shank, separable lean and fat, raw
veal, shank, separable lean only, raw
veal, shoulder, arm, separable lean and fat, cooked, braised
veal, shoulder, arm, separable lean and fat, cooked, roasted
veal, shoulder, arm, separable lean and fat, raw
veal, shoulder, arm, separable lean only, cooked, braised
veal, shoulder, arm, separable lean only, cooked, roasted
veal, shoulder, arm, separable lean only, raw
veal, shoulder, blade chop, separable lean and fat, cooked, grilled
veal, shoulder, blade chop, separable lean and fat, raw
veal, shoulder, blade chop, separable lean only, cooked, grilled
veal, shoulder, blade chop, separable lean only, raw
veal, shoulder, blade, separable lean and fat, cooked, braised
veal, shoulder, blade, separable lean and fat, cooked, roasted
veal, shoulder, blade, separable lean only, cooked, braised
veal, shoulder, blade, separable lean only, cooked, roasted
veal, shoulder, whole (arm and blade), separable lean and fat, cooked, braised
veal, shoulder, whole (arm and blade), separable lean and fat, cooked, roasted
veal, shoulder, whole (arm and blade), separable lean and fat, raw
veal, shoulder, whole (arm and blade), separable lean only, cooked, braised
veal, shoulder, whole (arm and blade), separable lean only, cooked, roasted
veal, shoulder, whole (arm and blade), separable lean only, raw
veal, sirloin, separable lean and fat, cooked, braised
veal, sirloin, separable lean and fat, cooked, roasted
veal, sirloin, separable lean and fat, raw
veal, sirloin, separable lean only, cooked, braised
veal, sirloin, separable lean only, cooked, roasted
veal, sirloin, separable lean only, raw
veal, variety meats and by-products, brain, cooked, braised
veal, variety meats and by-products, brain, cooked, pan-fried
veal, variety meats and by-products, brain, raw
veal, variety meats and by-products, heart, cooked, braised
veal, variety meats and by-products, heart, raw
veal, variety meats and by-products, kidneys, cooked, braised
veal, variety meats and by-products, kidneys, raw
veal, variety meats and by-products, liver, cooked, braised
veal, variety meats and by-products, liver, cooked, pan-fried
veal, variety meats and by-products, liver, raw
veal, variety meats and by-products, lungs, cooked, braised
veal, variety meats and by-products, lungs, raw
veal, variety meats and by-products, pancreas, cooked, braised
veal, variety meats and by-products, pancreas, raw
veal, variety meats and by-products, spleen, cooked, braised
veal, variety meats and by-products, spleen, raw
veal, variety meats and by-products, thymus, cooked, braised
veal, variety meats and by-products, thymus, raw
veal, variety meats and by-products, tongue, cooked, braised
veal, variety meats and by-products, tongue, raw
vegetable juice cocktail, canned
vegetable juice cocktail, low sodium, canned
vegetable juice, bolthouse farms, daily greens
vegetable oil, palm kernel
vegetable oil-butter spread, reduced calorie
vegetable smoothie, naked juice, kale blazer
vegetables, mixed (corn, lima beans, peas, green beans, carrots) canned, no salt added
vegetables, mixed, canned, drained solids
vegetables, mixed, canned, solids and liquids
vegetables, mixed, frozen, cooked, boiled, drained, with salt
vegetables, mixed, frozen, cooked, boiled, drained, without salt
vegetables, mixed, frozen, unprepared
vegetarian fillets
vegetarian meatloaf or patties
veggie burgers or soyburgers, unprepared
vermicelli, made from soy
vinegar, balsamic
vinegar, cider
vinegar, distilled
vinegar, red wine
vinespinach, (basella), raw
vital wheat gluten
vitasoy usa azumaya, extra firm tofu
vitasoy usa azumaya, firm tofu
vitasoy usa azumaya, silken tofu
vitasoy usa nasoya, lite silken tofu
vitasoy usa organic nasoya sprouted, tofu plus super firm
vitasoy usa organic nasoya, soft tofu
vitasoy usa organic nasoya, tofu plus extra firm
vitasoy usa organic nasoya, tofu plus firm
vitasoy usa, nasoya lite firm tofu
vitasoy usa, organic nasoya extra firm tofu
vitasoy usa, organic nasoya firm tofu
vitasoy usa, organic nasoya silken tofu
vitasoy usa, organic nasoya super firm cubed tofu
vitasoy usa, vitasoy light vanilla soymilk
vitasoy usa, vitasoy organic classic original soymilk
vitasoy usa, vitasoy organic creamy original soymilk
waffle, buttermilk, frozen, ready-to-heat, microwaved
waffle, buttermilk, frozen, ready-to-heat, toasted
waffle, plain, frozen, ready-to-heat, microwave
waffles, buttermilk, frozen, ready-to-heat
waffles, chocolate chip, frozen, ready-to-heat
waffles, gluten-free, frozen, ready-to-heat
waffles, plain, frozen, ready -to-heat, toasted
waffles, plain, frozen, ready-to-heat
waffles, plain, prepared from recipe
waffles, whole wheat, lowfat, frozen, ready-to-heat
walrus, liver, raw (alaska native)
walrus, meat and subcutaneous fat raw (alaska native)
walrus, meat, dried (alaska native)
walrus, meat, raw (alaska native)
wasabi
wasabi, root, raw
water, bottled, generic
water, bottled, non-carbonated, naya
water, non-carbonated, bottles, natural fruit flavors, sweetened with low calorie sweetener
water, with corn syrup and/or sugar and low calorie sweetener, fruit flavored
waterchestnuts, chinese, (matai), raw
waterchestnuts, chinese, canned, solids and liquids
watercress, raw
watermelon, raw
waxgourd, (chinese preserving melon), cooked, boiled, drained, with salt
waxgourd, (chinese preserving melon), cooked, boiled, drained, without salt
waxgourd, (chinese preserving melon), raw
wend'ys, crispy chicken sandwich
wendy's, chicken nuggets
wendy's, classic double, with cheese
wendy's, classic single hamburger, no cheese
wendy's, classic single hamburger, with cheese
wendy's, dave's hot 'n juicy 1/4 lb, single
wendy's, double stack, with cheese
wendy's, french fries
wendy's, frosty dairy dessert
wendy's, homestyle chicken fillet sandwich
wendy's, jr. hamburger, with cheese
wendy's, jr. hamburger, without cheese
wendy's, ultimate chicken grill sandwich
whale, beluga, eyes (alaska native)
whale, beluga, flipper, raw (alaska native)
whale, beluga, liver, raw (alaska native)
whale, beluga, meat, dried (alaska native)
whale, beluga, meat, raw (alaska native)
whale, bowhead, skin and subcutaneous fat (muktuk) (alaska native)
whale, bowhead, subcutaneous fat (blubber) (alaska native)
wheat bran, crude
wheat flour, white (industrial), 10% protein, bleached, enriched
wheat flour, white (industrial), 10% protein, bleached, unenriched
wheat flour, white (industrial), 10% protein, unbleached, enriched
wheat flour, white (industrial), 11.5% protein, bleached, enriched
wheat flour, white (industrial), 11.5% protein, bleached, unenriched
wheat flour, white (industrial), 11.5% protein, unbleached, enriched
wheat flour, white (industrial), 13% protein, bleached, enriched
wheat flour, white (industrial), 13% protein, bleached, unenriched
wheat flour, white (industrial), 15% protein, bleached, enriched
wheat flour, white (industrial), 15% protein, bleached, unenriched
wheat flour, white (industrial), 9% protein, bleached, enriched
wheat flour, white (industrial), 9% protein, bleached, unenriched
wheat flour, white, all-purpose, enriched, bleached
wheat flour, white, all-purpose, enriched, calcium-fortified
wheat flour, white, all-purpose, enriched, unbleached
wheat flour, white, all-purpose, self-rising, enriched
wheat flour, white, all-purpose, unenriched
wheat flour, white, bread, enriched
wheat flour, white, cake, enriched
wheat flour, white, tortilla mix, enriched
wheat flour, whole-grain
wheat flour, whole-grain, soft wheat
wheat flours, bread, unenriched
wheat germ, crude
wheat, durum
wheat, hard red spring
wheat, hard red winter
wheat, hard white
wheat, kamut khorasan, cooked
wheat, kamut khorasan, uncooked
wheat, soft red winter
wheat, soft white
wheat, sprouted
whey, acid, dried
whey, acid, fluid
whey, sweet, dried
whey, sweet, fluid
whipped cream substitute, dietetic, made from powdered mix
whipped topping, frozen, low fat
whiskey sour mix, bottled, with added potassium and sodium
wild rice, cooked
wild rice, raw
willow, leaves in oil (alaska native)
willow, young leaves, chopped (alaska native)
winged bean leaves, raw
winged bean tuber, raw
winged bean, immature seeds, cooked, boiled, drained, with salt
winged beans, immature seeds, cooked, boiled, drained, without salt
winged beans, immature seeds, raw
winged beans, mature seeds, cooked, boiled, with salt
winged beans, mature seeds, cooked, boiled, without salt
winged beans, mature seeds, raw
wocas, dried seeds, oregon, yellow pond lily (klamath)
wocas, tuber, cooked, oregon, yellow pond lily (klamath)
wonton wrappers (includes egg roll wrappers)
worthington chic-ketts, frozen, unprepared
worthington chili, canned, unprepared
worthington choplets, canned, unprepared
worthington diced chik, canned, unprepared
worthington dinner roast, frozen, unprepared
worthington frichik original, canned, unprepared
worthington fripats, frozen, unprepared
worthington leanies, frozen, unprepared
worthington low fat fri chik, canned, unprepared
worthington low fat veja-links, canned, unprepared
worthington meatless chicken roll, frozen, unprepared
worthington meatless corned beef roll, frozen, unprepared
worthington multigrain cutlets, canned, unprepared
worthington prime stakes, canned, unprepared
worthington prosage links, frozen, unprepared
worthington prosage roll, frozen, unprepared
worthington saucettes, canned, unprepared
worthington smoked turkey roll, frozen, unprepared
worthington stakelets, frozen, unprepared
worthington stripples, frozen, unprepared
worthington super links, canned, unprepared
worthington vegetable skallops, canned, unprepared
worthington vegetable steaks, canned, unprepared
worthington vegetarian burger, canned, unprepared
worthington veja-links, canned, unprepared
worthington wham (roll), frozen, unprepared
yachtwurst, with pistachio nuts, cooked
yam, cooked, boiled, drained, or baked, with salt
yam, cooked, boiled, drained, or baked, without salt
yam, raw
yambean (jicama), cooked, boiled, drained, with salt
yambean (jicama), cooked, boiled, drained, without salt
yambean (jicama), raw
yardlong bean, cooked, boiled, drained, with salt
yardlong bean, cooked, boiled, drained, without salt
yardlong bean, raw
yardlong beans, mature seeds, cooked, boiled, with salt
yardlong beans, mature seeds, cooked, boiled, without salt
yardlong beans, mature seeds, raw
yautia (tannier), raw
yeast extract spread
yellow rice with seasoning, dry packet mix, unprepared
yogurt parfait, lowfat, with fruit and granola
yogurt, chocolate, nonfat milk
yogurt, chocolate, nonfat milk, fortified with vitamin d
yogurt, frozen, flavors not chocolate, nonfat milk, with low-calorie sweetener
yogurt, frozen, flavors other than chocolate, lowfat
yogurt, fruit variety, nonfat
yogurt, fruit variety, nonfat, fortified with vitamin d
yogurt, fruit, low fat, 10 grams protein per 8 ounce
yogurt, fruit, low fat, 10 grams protein per 8 ounce, fortified with vitamin d
yogurt, fruit, low fat, 11 grams protein per 8 ounce
yogurt, fruit, low fat, 9 grams protein per 8 ounce
yogurt, fruit, low fat, 9 grams protein per 8 ounce, fortified with vitamin d
yogurt, fruit, lowfat, with low calorie sweetener
yogurt, fruit, lowfat, with low calorie sweetener, fortified with vitamin d
yogurt, greek, fruit, whole milk
yogurt, greek, nonfat, strawberry, chobani
yogurt, greek, nonfat, strawberry, dannon oikos
yogurt, greek, nonfat, vanilla, chobani
yogurt, greek, nonfat, vanilla, dannon oikos
yogurt, greek, plain, lowfat
yogurt, greek, plain, nonfat
yogurt, greek, plain, whole milk
yogurt, greek, strawberry, dannon oikos
yogurt, greek, strawberry, lowfat
yogurt, greek, strawberry, nonfat
yogurt, greek, vanilla, lowfat
yogurt, greek, vanilla, nonfat
yogurt, plain, low fat, 12 grams protein per 8 ounce
yogurt, plain, skim milk, 13 grams protein per 8 ounce
yogurt, plain, whole milk, 8 grams protein per 8 ounce
yogurt, vanilla flavor, lowfat milk, sweetened with low calorie sweetener
yogurt, vanilla or lemon flavor, nonfat milk, sweetened with low-calorie sweetener
yogurt, vanilla or lemon flavor, nonfat milk, sweetened with low-calorie sweetener, fortified with vitamin d
yogurt, vanilla, low fat, 11 grams protein per 8 ounce
yogurt, vanilla, low fat, 11 grams protein per 8 ounce, fortified with vitamin d
yogurt, vanilla, non-fat
yokan, prepared from adzuki beans and sugar
zwieback
"#;