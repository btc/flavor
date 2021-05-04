import scrapy
from usp.tree import sitemap_tree_for_homepage

if __name__ == "__main__":
    url = "https://cooking.nytimes.com"
    tree = sitemap_tree_for_homepage(url)
