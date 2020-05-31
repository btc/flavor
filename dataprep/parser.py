from parsec import string, generate, regex, sepBy, optional, eof, many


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
    return {"primary": name, "aliases": aliases}


cz = "[\-a-zA-zâéñ\s]"
chars = regex(f"{cz}+")
spaces = regex(r"\s*")


@generate
def quoted():

    # “panna cotta,” vegan
    name = yield (string("“") >> chars << regex(",?") << string("”")) << eof()
    return {"primary": name, "aliases": []}


@generate
def qualified_cuisine():

    # e.g. [Eastern] Mediterranean cuisines
    qualifier = yield optional(string("[") >> chars << string("]"), "")
    locale = yield spaces >> chars << spaces << string("cuisine") << eof()
    return {"primary": "", "aliases": [], "cuisine": locale}


@generate
def basic_cuisine():

    # e.g. Caribbean cuisine
    locale = yield regex("[A-Za-z\s]+ (cuisine|CUISINE)(S|s)?") << eof()
    return {"primary": "", "aliases": [], "cuisine": locale}


@generate
def examples():

    separator = string(",") >> spaces

    # e.g. chiles, e.g., habanero, jalapeño
    p = yield chars
    aliases = yield spaces >> string(", e.g., ") >> sepBy(chars, separator) << eof()
    return {"primary": p, "aliases": aliases}


@generate
def qualified():

    # e.g. pepper, black
    p = yield regex(f"{cz}+,\s+{cz}+") << eof()
    return {"primary": p}


@generate
def single():
    # e.g. beans
    p = yield regex(f"{cz}+") << eof()
    return {"primary": p}


@generate
def esp():
    # e.g. pumpkin (esp. amber or dark)
    p = yield regex(f"{cz}+") << regex("\(esp.*\)") << eof()
    p = p.strip()
    return {"primary": p}


combined_parser = (
    single
    ^ alias_parser
    ^ quoted
    ^ qualified_cuisine
    ^ basic_cuisine
    ^ examples
    ^ qualified
    ^ esp
)

