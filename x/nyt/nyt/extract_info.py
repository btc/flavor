from bs4 import BeautifulSoup
import os
import hashlib
import sys
import requests
import json
import pathlib


def strip(url):
    return url.rstrip()


if __name__ == "__main__":

    pathlib.Path("data").mkdir(parents=True, exist_ok=True)

    urls = map(strip, open("urls-raw.txt", "r").readlines())

    skip = set(map(strip, open("urls-not-recipe.txt", "r").readlines()))

    for i, url in enumerate(urls):

        if url in skip:
            print("skipping known non-recipe...")
            continue

        url_for_key = url.rstrip()  # RM: newline
        key = hashlib.md5(url_for_key.encode("utf-8")).hexdigest()
        path = "data/" + key + ".json"

        if os.path.exists(path):
            print("skipping processed url...")
            continue

        response = requests.get(url)
        txt = response.text
        soup = BeautifulSoup(txt, "html.parser")
        ld_tags = soup.findAll("script", {"type": "application/ld+json"})

        # We expect only one tag
        for tag in ld_tags:
            s = tag.string
            d = json.loads(s)

            if d["@type"] != "Recipe":
                with open("urls-not-recipe.txt", "a") as f:
                    f.write("%s\n" % url)
                print(d["@type"])
                continue

            if not "recipeIngredient" in d:
                # NB: we may not want to skip recipes without ingredients
                continue

            ingredients = d["recipeIngredient"]
            value = {
                "url": url_for_key,
                "data": d,
            }
            with open(path, "w") as f:
                json.dump(value, f)
            print(f"processed URL #{i}")
