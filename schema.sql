# UI: CRUD ingredient in family
# UI: CRUD affinity in ingredient

# NB: the list of affinities for a family is a merged list of affinities for each child ingredient

CREATE TABLE ingredients (

    # TODO can do non-sequential for this table? ulid?
    id INTEGER PRIMARY KEY,

    name VARCHAR NOT NULL
);

CREATE TABLE affinities (
    src INTEGER NOT NULL references ingredients(id) ON DELETE RESTRICT,
    dst INTEGER NOT NULL references ingredients(id) ON DELETE RESTRICT, 
    datasource INTEGER NOT NULL references datasources(id) ON DELETE RESTRICT,

    PRIMARY KEY (src, dst, datasource)
);

CREATE TABLE variety_groups (
    id INTEGER PRIMARY KEY,
    name VARCHAR NOT NULL
);

CREATE TABLE variety_groups_ingredients (
    variety_group INTEGER NOT NULL references variety_groups(id) ON DELETE CASCADE,
    ingredient INTEGER NOT NULL references ingredients(id) ON DELETE CASCADE, 

    PRIMARY KEY (parent, child)
);


CREATE TABLE datasources (
    id INTEGER PRIMARY KEY,
    name VARCHAR NOT NULL
);

INSERT INTO datasources (id, name) VALUES 
    (1, "The Vegetarian Flavor Bible"),
    (2, "The Flavor Bible");

insert into ingredients (id, name) VALUES 
    (3, "potatoes, blue");

insert into variety_groups (id, name) VALUES 
    (4, "potatoes");

insert into variety_groups_ingredients (variety_group, ingredient) VALUES 
    (4, 3);

# TODO potatoes points to X, Y, Z ingredients
