use spider::website::Website;

fn main() {
    let mut website: Website = Website::new("https://choosealicense.com");
    website.configuration.respect_robots_txt = true;
    website.configuration.verbose = true; // Defaults to false
    website.configuration.delay = 2000; // Defaults to 250 ms

    // TODO: why is this option not present?
    // website.configuration.concurrency = 10; // Defaults to 4

    website.configuration.user_agent = "myapp/version"; // Defaults to spider/x.y.z, where x.y.z is the library version
    website.crawl();

    for page in website.get_pages() {
        println!("- {}", page.get_url());
    }
}
