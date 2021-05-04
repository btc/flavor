import scrapy
from bs4 import BeautifulSoup

from scrapy.crawler import CrawlerProcess
from scrapy.spiders import SitemapSpider

# NB: to collect all unique URLs from sitemaps
NYT_URLS = set()


class NYTCookingSpider(SitemapSpider):

    custom_settings = {"CLOSESPIDER_PAGECOUNT": 100}

    name = "nyt"

    sitemap_urls = [
        "https://cooking.nytimes.com/robots.txt",
    ]

    def parse(self, response):
        NYT_URLS.add(response.url)
        txt = response.text
        soup = BeautifulSoup(txt, "html.parser")


if __name__ == "__main__":

    # NB: user agent value copied from internet.
    process = CrawlerProcess(
        {"USER_AGENT": "Mozilla/4.0 (compatible; MSIE 7.0; Windows NT 5.1)"}
    )

    process.crawl(NYTCookingSpider)
    process.start()  # NB: script will block here until the crawling is finished

    print("found some URLs. count:")
    print(len(NYT_URLS))

    # write all URLs to a file on disk
    # NB: sorted for cleaner diffs when we re-scrape and update the URLs
    sorted_urls = sorted(list(NYT_URLS))
    with open("urls-raw.txt", "w") as f:
        for url in sorted_urls:
            f.write("%s\n" % url)
