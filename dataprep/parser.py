import re
from parsec import string, generate, regex, sepBy, optional, eof, many
from functools import cached_property

# DOCS: https://pythonhosted.org/parsec/documentation.html
# SO: https://stackoverflow.com/questions/57368870/simply-using-parsec-in-python


def composite_parser():
    return (
        single
        ^ alias_parser
        ^ quoted
        ^ qualified_cuisine
        ^ basic_cuisine
        ^ examples
        ^ qualified
        ^ esp_parens
    )


# TODO don't be permissive here
@generate
def alias_parser():

    name = yield regex(r"[a-zA-Z]+")

    maybeAnd = string("AND") | string("and")
    alias = regex(r"[A-Z]+(\s+[A-Z]+)*")
    separator = (string(",") >> spaces) | (regex("\s*and/or\s*"))

    aliases = (
        yield spaces
        >> string("(")
        >> maybeAnd
        >> spaces
        >> sepBy(alias, separator)
        << string(")")
        << eof()
    )
    return {"_p": "alias_parser", "primary": name, "aliases": aliases}


cz = "[\-a-zA-zâéñ\s]"
chars = regex(f"{cz}+")
spaces = regex(r"\s*")


@generate
def quoted():

    # “panna cotta,” vegan
    name = yield (string("“") >> chars << regex(",?") << string("”")) << eof()
    return {"_p": "quoted", "primary": name, "aliases": []}


@generate
def qualified_cuisine():

    # e.g. [Eastern] Mediterranean cuisines
    qualifier = yield optional(string("[") >> chars << string("]"), "")
    locale = yield spaces >> chars << spaces << string("cuisine") << eof()
    return {"_p": "qualified_cuisine", "primary": "", "aliases": [], "cuisine": locale}


@generate
def basic_cuisine():

    # e.g. Caribbean cuisine
    # TODO can do case-insensitive?
    locale = yield regex("[A-Za-z\s]+ (cuisine|CUISINE)(S|s)?") << eof()
    return {"_p": "basic_cuisine", "primary": "", "aliases": [], "cuisine": locale}


@generate
def examples():

    separator = string(",") >> spaces

    # e.g. chiles, e.g., habanero, jalapeño
    p = yield regex("(.+?)(?=, e.g., )")

    # "squash, winter, e.g., butternut",
    eg = regex(", e.g., ")
    aliases = yield eg >> sepBy(chars, separator) << eof()
    return {"_p": "examples", "primary": p, "aliases": aliases}


tok_pat = re.compile(f"({cz}+)")


@generate
def qualified():

    # e.g. pepper, black
    p = yield regex(f"{cz}+,\s+{cz}+") << eof()
    m = tok_pat.match(p)
    fst = m[0]
    return {"_p": "qualified", "primary": p, "aliases": [fst]}


@generate
def single():
    # e.g. beans
    p = yield regex(f"{cz}+") << eof()
    return {"_p": "single", "primary": p}


@generate
def esp_parens():
    # e.g. pumpkin (esp. amber or dark)
    p = yield regex(f"{cz}+") << regex("\(esp.*\)") << eof()
    # TODO capture the part after esp
    p = p.strip()
    return {"_p": "esp_parens", "primary": p}
