-- Mikuura — indexes for common query patterns

-- locations
CREATE INDEX idx_locations_parent       ON locations(parent_id);

-- item types & EAV
CREATE INDEX idx_type_fields_type_order ON item_type_fields(type_id, sort_order);
CREATE INDEX idx_field_values_item      ON item_field_values(item_id);
CREATE INDEX idx_field_values_field     ON item_field_values(field_id);

-- items
CREATE INDEX idx_items_type_id          ON items(type_id);
CREATE INDEX idx_items_location_id      ON items(location_id);
CREATE INDEX idx_items_condition        ON items(condition);
CREATE INDEX idx_items_asset_tag        ON items(asset_tag);
CREATE INDEX idx_items_barcode          ON items(barcode);
CREATE INDEX idx_items_created_at       ON items(created_at);
CREATE INDEX idx_items_updated_at       ON items(updated_at);

-- images
CREATE INDEX idx_images_item_order      ON item_images(item_id, sort_order);

-- history
CREATE INDEX idx_item_history_item_id   ON item_history(item_id);
CREATE INDEX idx_item_history_changed   ON item_history(changed_at);
