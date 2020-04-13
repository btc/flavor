schema

recipe

is_spice:bool (TODO based on spice index)
spice_timing: early or late (TODO regex search notes)

id:int (by alphabetical)
notes:list(string)
title_original:string (unmodified)
title_normalized:string (correcting for case [title case])
title_minimal:string (removing things in parens)
assocs:list(int) (todo match assocs to items in ingreds table)
assocs_raw:list(string)
affinities:list(string) (todo find by pattern or by heading)
