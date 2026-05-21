-- Mikuura — triggers for runtime constraint enforcement

-- box_status validation (SQLite has no ALTER TABLE ADD CONSTRAINT)
CREATE TRIGGER items_box_status_insert
BEFORE INSERT ON items FOR EACH ROW
WHEN NEW.box_status NOT IN ('UNKNOWN', 'WITH BOX', 'NO BOX', 'DAMAGED BOX')
BEGIN
    SELECT RAISE(ABORT, 'Invalid box_status: must be UNKNOWN, WITH BOX, NO BOX, or DAMAGED BOX');
END;

CREATE TRIGGER items_box_status_update
BEFORE UPDATE ON items FOR EACH ROW
WHEN NEW.box_status NOT IN ('UNKNOWN', 'WITH BOX', 'NO BOX', 'DAMAGED BOX')
BEGIN
    SELECT RAISE(ABORT, 'Invalid box_status: must be UNKNOWN, WITH BOX, NO BOX, or DAMAGED BOX');
END;
