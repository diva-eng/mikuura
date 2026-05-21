-- Mikuura — seed data: item types and their custom field definitions

-- ── Item types ────────────────────────────────────────────────────────────────
INSERT INTO item_types (id, name, slug, sort_order) VALUES
    ('01000000000000000000000000000001', 'Scale Figure',        'scale-figure',   1),
    ('01000000000000000000000000000002', 'Nendoroid',           'nendoroid',      2),
    ('01000000000000000000000000000003', 'figma',               'figma',          3),
    ('01000000000000000000000000000004', 'Prize Figure',        'prize-figure',   4),
    ('01000000000000000000000000000005', 'Garage Kit',          'garage-kit',     5),
    ('01000000000000000000000000000006', 'Dollfie Dream',       'dollfie-dream',  6),
    ('01000000000000000000000000000007', 'DD Outfit',           'dd-outfit',      7),
    ('01000000000000000000000000000008', 'DD Wig',              'dd-wig',         8),
    ('01000000000000000000000000000009', 'DD Part / Accessory', 'dd-part',        9),
    ('0100000000000000000000000000000a', 'CD / Vinyl',          'cd-vinyl',      10),
    ('0100000000000000000000000000000b', 'Blu-ray / DVD',       'bluray-dvd',    11),
    ('0100000000000000000000000000000c', 'Video Game',          'video-game',    12),
    ('0100000000000000000000000000000d', 'Game Console',        'game-console',  13),
    ('0100000000000000000000000000000e', 'Book / Manga',        'book-manga',    14),
    ('0100000000000000000000000000000f', 'Doujinshi',           'doujinshi',     15),
    ('01000000000000000000000000000010', 'Art Book',            'art-book',      16),
    ('01000000000000000000000000000011', 'Tapestry',            'tapestry',      17),
    ('01000000000000000000000000000012', 'Acrylic Stand',       'acrylic-stand', 18),
    ('01000000000000000000000000000013', 'Concert Good',        'concert-good',  19),
    ('01000000000000000000000000000014', 'Merchandise',         'merchandise',   20),
    ('01000000000000000000000000000015', 'Software',            'software',      21),
    ('01000000000000000000000000000016', 'Electronics',         'electronics',   22),
    ('01000000000000000000000000000017', 'Other',               'other',         23);

-- ── Custom fields: Scale Figure ───────────────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('02000000000000000000000000000001', '01000000000000000000000000000001', 'manufacturer',  'Manufacturer',   'text',   NULL, 0, 1),
    ('02000000000000000000000000000002', '01000000000000000000000000000001', 'scale',         'Scale',          'select', '["1/7","1/8","1/4","1/6","1/3","Non-scale","Other"]', 0, 2),
    ('02000000000000000000000000000003', '01000000000000000000000000000001', 'sculptor',      'Sculptor',       'text',   NULL, 0, 3),
    ('02000000000000000000000000000004', '01000000000000000000000000000001', 'character',     'Character',      'text',   NULL, 0, 4),
    ('02000000000000000000000000000005', '01000000000000000000000000000001', 'origin_work',   'Origin Work',    'text',   NULL, 0, 5),
    ('02000000000000000000000000000006', '01000000000000000000000000000001', 'release_date',  'Release Date',   'date',   NULL, 0, 6),
    ('02000000000000000000000000000007', '01000000000000000000000000000001', 'limited',       'Limited Edition','bool',   NULL, 0, 7);

-- ── Custom fields: Nendoroid ──────────────────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('02000000000000000000000000000010', '01000000000000000000000000000002', 'nendoroid_no',  'Nendoroid No.',  'text',   NULL, 0, 1),
    ('02000000000000000000000000000011', '01000000000000000000000000000002', 'character',     'Character',      'text',   NULL, 0, 2),
    ('02000000000000000000000000000012', '01000000000000000000000000000002', 'origin_work',   'Origin Work',    'text',   NULL, 0, 3),
    ('02000000000000000000000000000013', '01000000000000000000000000000002', 'release_date',  'Release Date',   'date',   NULL, 0, 4),
    ('02000000000000000000000000000014', '01000000000000000000000000000002', 'rerelease',     'Re-release',     'bool',   NULL, 0, 5),
    ('02000000000000000000000000000015', '01000000000000000000000000000002', 'swappable_faces','Swappable Faces','number', NULL, 0, 6);

-- ── Custom fields: figma ──────────────────────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('02000000000000000000000000000020', '01000000000000000000000000000003', 'figma_no',      'figma No.',      'text',   NULL, 0, 1),
    ('02000000000000000000000000000021', '01000000000000000000000000000003', 'character',     'Character',      'text',   NULL, 0, 2),
    ('02000000000000000000000000000022', '01000000000000000000000000000003', 'origin_work',   'Origin Work',    'text',   NULL, 0, 3),
    ('02000000000000000000000000000023', '01000000000000000000000000000003', 'release_date',  'Release Date',   'date',   NULL, 0, 4);

-- ── Custom fields: Prize Figure ───────────────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('02000000000000000000000000000030', '01000000000000000000000000000004', 'manufacturer',  'Manufacturer',   'text',   NULL, 0, 1),
    ('02000000000000000000000000000031', '01000000000000000000000000000004', 'character',     'Character',      'text',   NULL, 0, 2),
    ('02000000000000000000000000000032', '01000000000000000000000000000004', 'origin_work',   'Origin Work',    'text',   NULL, 0, 3),
    ('02000000000000000000000000000033', '01000000000000000000000000000004', 'prize_type',    'Prize Type',     'select', '["A-賞","B-賞","C-賞","D-賞","E-賞","F-賞","ラスト賞","Other"]', 0, 4),
    ('02000000000000000000000000000034', '01000000000000000000000000000004', 'release_date',  'Release Date',   'date',   NULL, 0, 5);

-- ── Custom fields: Garage Kit ─────────────────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('02000000000000000000000000000040', '01000000000000000000000000000005', 'circle',        'Circle',         'text',   NULL, 0, 1),
    ('02000000000000000000000000000041', '01000000000000000000000000000005', 'sculptor',      'Sculptor',       'text',   NULL, 0, 2),
    ('02000000000000000000000000000042', '01000000000000000000000000000005', 'character',     'Character',      'text',   NULL, 0, 3),
    ('02000000000000000000000000000043', '01000000000000000000000000000005', 'origin_work',   'Origin Work',    'text',   NULL, 0, 4),
    ('02000000000000000000000000000044', '01000000000000000000000000000005', 'scale',         'Scale',          'select', '["1/7","1/8","1/4","1/6","1/3","Non-scale","Other"]', 0, 5),
    ('02000000000000000000000000000045', '01000000000000000000000000000005', 'assembled',     'Assembled',      'bool',   NULL, 0, 6),
    ('02000000000000000000000000000046', '01000000000000000000000000000005', 'painted',       'Painted',        'bool',   NULL, 0, 7),
    ('02000000000000000000000000000047', '01000000000000000000000000000005', 'event',         'Event',          'text',   NULL, 0, 8);

-- ── Custom fields: Dollfie Dream ─────────────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('02000000000000000000000000000050', '01000000000000000000000000000006', 'head_type',     'Head Type',      'select', '["DD","DDH","DDS","DDII","MDD","Other"]', 0, 1),
    ('02000000000000000000000000000051', '01000000000000000000000000000006', 'body_type',     'Body Type',      'select', '["DD","DDS","DDII","DDdy","DDdyS","MDD","Other"]', 0, 2),
    ('02000000000000000000000000000052', '01000000000000000000000000000006', 'skin_tone',     'Skin Tone',      'select', '["Normal","White","Sunlight","Other"]', 0, 3),
    ('02000000000000000000000000000053', '01000000000000000000000000000006', 'eye_type',      'Eye Type',       'text',   NULL, 0, 4),
    ('02000000000000000000000000000054', '01000000000000000000000000000006', 'character',     'Character',      'text',   NULL, 0, 5),
    ('02000000000000000000000000000055', '01000000000000000000000000000006', 'limited',       'Limited Edition','bool',   NULL, 0, 6),
    ('02000000000000000000000000000056', '01000000000000000000000000000006', 'release_date',  'Release Date',   'date',   NULL, 0, 7);

-- ── Custom fields: DD Outfit ──────────────────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('02000000000000000000000000000060', '01000000000000000000000000000007', 'manufacturer',  'Manufacturer',   'text',   NULL, 0, 1),
    ('02000000000000000000000000000061', '01000000000000000000000000000007', 'compatible',    'Compatible Body','multi-select', '["DD","DDS","DDII","DDdy","MDD"]', 0, 2),
    ('02000000000000000000000000000062', '01000000000000000000000000000007', 'character',     'Character',      'text',   NULL, 0, 3),
    ('02000000000000000000000000000063', '01000000000000000000000000000007', 'set_contents',  'Set Contents',   'textarea',NULL, 0, 4),
    ('02000000000000000000000000000064', '01000000000000000000000000000007', 'limited',       'Limited Edition','bool',   NULL, 0, 5);

-- ── Custom fields: DD Wig ─────────────────────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('02000000000000000000000000000070', '01000000000000000000000000000008', 'manufacturer',  'Manufacturer',   'text',   NULL, 0, 1),
    ('02000000000000000000000000000071', '01000000000000000000000000000008', 'color',         'Color',          'color',  NULL, 0, 2),
    ('02000000000000000000000000000072', '01000000000000000000000000000008', 'style',         'Style',          'text',   NULL, 0, 3),
    ('02000000000000000000000000000073', '01000000000000000000000000000008', 'length',        'Length',         'select', '["Short","Medium","Long","Extra Long"]', 0, 4);

-- ── Custom fields: DD Part / Accessory ───────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('02000000000000000000000000000080', '01000000000000000000000000000009', 'manufacturer',  'Manufacturer',   'text',   NULL, 0, 1),
    ('02000000000000000000000000000081', '01000000000000000000000000000009', 'part_type',     'Part Type',      'select', '["Eye Chip","Hand Part","Bust Part","Head","Other"]', 0, 2),
    ('02000000000000000000000000000082', '01000000000000000000000000000009', 'compatible',    'Compatible Body','multi-select', '["DD","DDS","DDII","DDdy","MDD"]', 0, 3);

-- ── Custom fields: CD / Vinyl ─────────────────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('02000000000000000000000000000090', '0100000000000000000000000000000a', 'catalog_no',    'Catalog No.',    'text',   NULL, 0, 1),
    ('02000000000000000000000000000091', '0100000000000000000000000000000a', 'artist',        'Artist',         'text',   NULL, 0, 2),
    ('02000000000000000000000000000092', '0100000000000000000000000000000a', 'label',         'Label',          'text',   NULL, 0, 3),
    ('02000000000000000000000000000093', '0100000000000000000000000000000a', 'media_type',    'Media Type',     'select', '["CD","CD Single","Maxi Single","CD+BD","CD+DVD","Vinyl LP","Vinyl EP","Vinyl Single","Other"]', 0, 4),
    ('02000000000000000000000000000094', '0100000000000000000000000000000a', 'release_date',  'Release Date',   'date',   NULL, 0, 5),
    ('02000000000000000000000000000095', '0100000000000000000000000000000a', 'pressing',      'Pressing',       'select', '["First Press","Regular","Limited","Other"]', 0, 6),
    ('02000000000000000000000000000096', '0100000000000000000000000000000a', 'disc_count',    'Disc Count',     'number', NULL, 0, 7);

-- ── Custom fields: Blu-ray / DVD ─────────────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('020000000000000000000000000000a0', '0100000000000000000000000000000b', 'catalog_no',    'Catalog No.',    'text',   NULL, 0, 1),
    ('020000000000000000000000000000a1', '0100000000000000000000000000000b', 'media_type',    'Media Type',     'select', '["Blu-ray","DVD","4K UHD","Blu-ray+CD","DVD+CD","Other"]', 0, 2),
    ('020000000000000000000000000000a2', '0100000000000000000000000000000b', 'release_date',  'Release Date',   'date',   NULL, 0, 3),
    ('020000000000000000000000000000a3', '0100000000000000000000000000000b', 'disc_count',    'Disc Count',     'number', NULL, 0, 4),
    ('020000000000000000000000000000a4', '0100000000000000000000000000000b', 'region',        'Region',         'select', '["Region A","Region B","Region C","Region Free","Region 2","Region 1","Other"]', 0, 5),
    ('020000000000000000000000000000a5', '0100000000000000000000000000000b', 'edition',       'Edition',        'select', '["Standard","Limited","Collector","Box Set","Other"]', 0, 6);

-- ── Custom fields: Video Game ─────────────────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('020000000000000000000000000000b0', '0100000000000000000000000000000c', 'platform',      'Platform',       'select', '["Nintendo Switch","PS5","PS4","PS3","Xbox Series","Xbox One","PC","3DS","Vita","GBA","DS","Wii U","Wii","GameCube","N64","SNES","Famicom","Other"]', 0, 1),
    ('020000000000000000000000000000b1', '0100000000000000000000000000000c', 'region',        'Region',         'select', '["Japan","USA","Europe","Asia","Other"]', 0, 2),
    ('020000000000000000000000000000b2', '0100000000000000000000000000000c', 'release_date',  'Release Date',   'date',   NULL, 0, 3),
    ('020000000000000000000000000000b3', '0100000000000000000000000000000c', 'publisher',     'Publisher',      'text',   NULL, 0, 4),
    ('020000000000000000000000000000b4', '0100000000000000000000000000000c', 'edition',       'Edition',        'select', '["Standard","Limited","Collector","Day One","Other"]', 0, 5),
    ('020000000000000000000000000000b5', '0100000000000000000000000000000c', 'has_manual',    'Has Manual',     'bool',   NULL, 0, 6),
    ('020000000000000000000000000000b6', '0100000000000000000000000000000c', 'completed',     'Completed',      'bool',   NULL, 0, 7);

-- ── Custom fields: Game Console ───────────────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('020000000000000000000000000000c0', '0100000000000000000000000000000d', 'region',        'Region',         'select', '["Japan","USA","Europe","Asia","Other"]', 0, 1),
    ('020000000000000000000000000000c1', '0100000000000000000000000000000d', 'color',         'Color Variant',  'text',   NULL, 0, 2),
    ('020000000000000000000000000000c2', '0100000000000000000000000000000d', 'serial_no',     'Serial No.',     'text',   NULL, 0, 3),
    ('020000000000000000000000000000c3', '0100000000000000000000000000000d', 'functional',    'Functional',     'bool',   NULL, 0, 4),
    ('020000000000000000000000000000c4', '0100000000000000000000000000000d', 'accessories',   'Included Accessories', 'multi-select', '["Controller","Power Cable","AV Cable","HDMI Cable","Memory Card","Manual","Other"]', 0, 5);

-- ── Custom fields: Book / Manga ───────────────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('020000000000000000000000000000d0', '0100000000000000000000000000000e', 'isbn',          'ISBN',           'text',   NULL, 0, 1),
    ('020000000000000000000000000000d1', '0100000000000000000000000000000e', 'author',        'Author',         'text',   NULL, 0, 2),
    ('020000000000000000000000000000d2', '0100000000000000000000000000000e', 'publisher',     'Publisher',      'text',   NULL, 0, 3),
    ('020000000000000000000000000000d3', '0100000000000000000000000000000e', 'volume_no',     'Volume No.',     'number', NULL, 0, 4),
    ('020000000000000000000000000000d4', '0100000000000000000000000000000e', 'release_date',  'Release Date',   'date',   NULL, 0, 5),
    ('020000000000000000000000000000d5', '0100000000000000000000000000000e', 'edition',       'Edition',        'select', '["Standard","Limited","Deluxe","Omnibus","Other"]', 0, 6);

-- ── Custom fields: Doujinshi ──────────────────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('020000000000000000000000000000e0', '0100000000000000000000000000000f', 'circle',        'Circle',         'text',   NULL, 0, 1),
    ('020000000000000000000000000000e1', '0100000000000000000000000000000f', 'author',        'Author',         'text',   NULL, 0, 2),
    ('020000000000000000000000000000e2', '0100000000000000000000000000000f', 'origin_work',   'Origin Work',    'text',   NULL, 0, 3),
    ('020000000000000000000000000000e3', '0100000000000000000000000000000f', 'event',         'Event',          'text',   NULL, 0, 4),
    ('020000000000000000000000000000e4', '0100000000000000000000000000000f', 'event_date',    'Event Date',     'date',   NULL, 0, 5),
    ('020000000000000000000000000000e5', '0100000000000000000000000000000f', 'page_count',    'Page Count',     'number', NULL, 0, 6);

-- ── Custom fields: Art Book ───────────────────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('020000000000000000000000000000f0', '01000000000000000000000000000010', 'isbn',          'ISBN',           'text',   NULL, 0, 1),
    ('020000000000000000000000000000f1', '01000000000000000000000000000010', 'publisher',     'Publisher',      'text',   NULL, 0, 2),
    ('020000000000000000000000000000f2', '01000000000000000000000000000010', 'release_date',  'Release Date',   'date',   NULL, 0, 3),
    ('020000000000000000000000000000f3', '01000000000000000000000000000010', 'limited',       'Limited Edition','bool',   NULL, 0, 4);

-- ── Custom fields: Tapestry ───────────────────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('02000000000000000000000000000100', '01000000000000000000000000000011', 'manufacturer',  'Manufacturer',   'text',   NULL, 0, 1),
    ('02000000000000000000000000000101', '01000000000000000000000000000011', 'character',     'Character',      'text',   NULL, 0, 2),
    ('02000000000000000000000000000102', '01000000000000000000000000000011', 'size',          'Size (cm)',       'text',   NULL, 0, 3),
    ('02000000000000000000000000000103', '01000000000000000000000000000011', 'limited',       'Limited Edition','bool',   NULL, 0, 4),
    ('02000000000000000000000000000104', '01000000000000000000000000000011', 'event',         'Event',          'text',   NULL, 0, 5);

-- ── Custom fields: Acrylic Stand ─────────────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('02000000000000000000000000000110', '01000000000000000000000000000012', 'manufacturer',  'Manufacturer',   'text',   NULL, 0, 1),
    ('02000000000000000000000000000111', '01000000000000000000000000000012', 'character',     'Character',      'text',   NULL, 0, 2),
    ('02000000000000000000000000000112', '01000000000000000000000000000012', 'size',          'Size (cm)',       'text',   NULL, 0, 3),
    ('02000000000000000000000000000113', '01000000000000000000000000000012', 'event',         'Event',          'text',   NULL, 0, 4);

-- ── Custom fields: Concert Good ───────────────────────────────────────────────
INSERT INTO item_type_fields (id, type_id, key, label, field_type, options, required, sort_order) VALUES
    ('02000000000000000000000000000120', '01000000000000000000000000000013', 'good_type',     'Good Type',      'select', '["T-Shirt","Muffler Towel","Penlight","Bracelet","Pin Badge","Clear File","Poster","Uchiwa Fan","Pamphlet","Photo","Other"]', 0, 1),
    ('02000000000000000000000000000121', '01000000000000000000000000000013', 'event',         'Event',          'text',   NULL, 0, 2),
    ('02000000000000000000000000000122', '01000000000000000000000000000013', 'event_date',    'Event Date',     'date',   NULL, 0, 3),
    ('02000000000000000000000000000123', '01000000000000000000000000000013', 'artist',        'Artist',         'text',   NULL, 0, 4);
