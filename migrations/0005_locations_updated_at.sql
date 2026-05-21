-- L4: Add updated_at to locations table
ALTER TABLE locations ADD COLUMN updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ','now'));

-- Keep updated_at current on every UPDATE
CREATE TRIGGER locations_updated_at
AFTER UPDATE ON locations FOR EACH ROW
BEGIN
    UPDATE locations SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ','now') WHERE id = NEW.id;
END;
