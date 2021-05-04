import scrapy
from scrapy.crawler import CrawlerProcess
from scrapy.spiders import SitemapSpider


NYT_URLS = set()


class NYTCookingSpider(SitemapSpider):

    name = "nyt"

    sitemap_urls = [
        "https://cooking.nytimes.com/robots.txt",
    ]

    def parse(self, response):
        NYT_URLS.add(response.url)


if __name__ == "__main__":

    process = CrawlerProcess(
        {"USER_AGENT": "Mozilla/4.0 (compatible; MSIE 7.0; Windows NT 5.1)"}
    )

    process.crawl(NYTCookingSpider)
    process.start()  # the script will block here until the crawling is finished

    print("found some URLs. count:")
    print(len(NYT_URLS))

    # convert to sorted list and write all URLs to a file on disk
    sorted_urls = sorted(list(NYT_URLS))
    with open("urls-raw.txt", "w") as f:
        for url in sorted_urls:
            f.write("%s\n" % url)
