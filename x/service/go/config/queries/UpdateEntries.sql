INSERT INTO entries (
    user_id, 
    ingredient_id, 
    list_id, 
    entry_state, 
    updated_at
) 
	VALUES (
        $1, 
        $2, 
        $3, 
        $4, 
        $5
    )
    ON CONFLICT (
        user_id, ingredient_id, list_id
    ) DO UPDATE 
        SET entry_state = $4, updated_at = $5
        WHERE entries.updated_at < EXCLUDED.updated_at;
