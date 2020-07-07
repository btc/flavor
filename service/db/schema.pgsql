BEGIN;
CREATE TABLE list_entries (
  ingredient_id BIGINT NOT NULL,
  list_id BIGINT NOT NULL,
  user_id BIGINT NOT NULL,
  state BIGINT NOT NULL CHECK ( state IN (0, 1, 2) ),
  updated_at TIMESTAMP
);
COMMIT;
