-- The public face of a building: text and pictures cleared for anonymous readers. Kept
-- out of `properties.doc`, so nothing internal can reach the public routes by accident.
-- The rows are inserted here, not in `seed()`: prod is restored from a backup and never
-- seeded.
-- `property_id` has no foreign key: on a fresh DB this runs before any property exists.
CREATE TABLE public_buildings (
	slug TEXT PRIMARY KEY,
	property_id TEXT NOT NULL UNIQUE,
	position INTEGER NOT NULL UNIQUE,
	name TEXT NOT NULL,
	address TEXT NOT NULL,
	floors INTEGER CHECK (floors > 0),
	building_type TEXT,
	-- JSON array, one string per paragraph
	description TEXT NOT NULL CHECK (json_type(description) = 'array'),
	-- the day the facts last changed, not the day the row was written
	as_of TEXT NOT NULL
);
CREATE TABLE public_images (
	building_slug TEXT NOT NULL REFERENCES public_buildings(slug),
	id TEXT NOT NULL,
	position INTEGER NOT NULL,
	src TEXT NOT NULL,
	kind TEXT NOT NULL CHECK (kind IN ('photo', 'render', 'plan', 'interior')),
	medium TEXT NOT NULL CHECK (medium IN ('photo', 'render', 'ai', 'drawing')),
	alt TEXT NOT NULL,
	caption TEXT NOT NULL,
	credit TEXT NOT NULL,
	width INTEGER NOT NULL CHECK (width > 0),
	height INTEGER NOT NULL CHECK (height > 0),
	cover INTEGER NOT NULL CHECK (cover IN (0, 1)),
	PRIMARY KEY (building_slug, id),
	UNIQUE (building_slug, position)
);
CREATE UNIQUE INDEX public_images_one_cover ON public_images (building_slug) WHERE cover = 1;

-- `service` is `allocations.service` in invest. Empty until the owner gives the weights.
CREATE TABLE allocation_buildings (
	service TEXT NOT NULL,
	building_slug TEXT NOT NULL REFERENCES public_buildings(slug),
	-- basis points of the fund: 10000 = the whole fund
	weight_bps INTEGER NOT NULL CHECK (weight_bps BETWEEN 1 AND 10000),
	as_of TEXT NOT NULL,
	PRIMARY KEY (service, building_slug)
);

INSERT INTO public_buildings (slug, property_id, position, name, address, floors, building_type, description, as_of) VALUES
	('tms', 'c19bded1-1a13-49ad-a0f0-549b2aec2d0e', 1, 'TMS Luxury Hotel & Residence', '28 Nguyễn Huệ, Quy Nhơn', 42, 'Hotel and tourist apartments',
		'["A 42-floor beachfront tower at 28 Nguyễn Huệ, about 240 m from the city beach.","Floors 4 to 28 hold apartments. The five-star rooms on floors 29 to 41 are run as the Grand Hyams Hotel, and there is a sky bar at the top.","Construction started in 2017, and the building has operated since 2022. Ownership certificates are still being issued."]',
		'2026-06-23'),
	('q1', 'b41510ef-1e74-4d4f-a15c-1dfafdd0ee5a', 2, 'Q1 Tower', '1 Ngô Mây, Quy Nhơn', NULL, 'Hotel and tourist apartments',
		'["A beachfront building at 1 Ngô Mây, also marketed as Cadia Quy Nhơn. It faces Quy Nhơn beach and Nguyễn Tất Thành square.","The plot covers 5,246 m². The plan combines tourism apartments and a hotel to a five-star standard, operated to the Wyndham standard, with smart-home systems.","Construction started in June 2022. The building is not handed over yet, and the number of floors is to be confirmed."]',
		'2026-06-20'),
	('melody', '9a5a7d3b-cd42-4d65-a426-5b705a3d0cc9', 3, 'Quy Nhơn Melody', 'An Dương Vương and Chương Dương streets, Quy Nhơn', 35, 'Apartments and shops',
		'["Two 35-floor towers on the An Dương Vương and Chương Dương beachfront. They are named Tropical and Flamenco.","The buildings follow a four-star standard for seafront tourism apartments, with shops at street level.","The structure reached its full height in 2021. The project was completed in December 2023 and handed over in early 2024."]',
		'2026-06-20'),
	('triton', '9c4acfee-9597-455e-b983-b60143fdaa90', 4, 'Triton Sky Residence', '72B Tây Sơn, Quy Nhơn Nam', 48, NULL,
		'["A planned 48-storey tower with four basement levels at 72B Tây Sơn, on a central main road.","The project launched in 2025. The specification is not final yet, so details on this sheet can change.","The building is under construction and is not handed over. We will add photos when we have them."]',
		'2026-06-20'),
	('calla', '12958cdb-b5e1-4aa3-80dd-91a8b9048916', 5, 'The Calla', 'Vũng Chua green urban area, road QL1D, Ghềnh Ráng', 29, 'Apartments and shophouses',
		'["A 29-floor tower, about 100 m tall, in the Vũng Chua green urban area. The beach is about 800 m away.","It stands between the hills and the sea, so homes look to the mountains, the water or the city. They have one to three bedrooms, above a podium with shophouses.","The building is completed, and ownership certificates are available. Armo, the developer, is based in Bình Định."]',
		'2026-06-20'),
	('ecolife', '1eeab4aa-c377-4fcb-aebd-57f917a0b844', 6, 'Ecolife Riverside', 'Điện Biên Phủ street, Quy Nhơn', 27, 'Apartments',
		'["A 27-floor building on Điện Biên Phủ street, along the Hà Thanh river.","Capital House, the developer, is a Hà Nội company that specialises in green buildings. It is behind the Ecolife and Ecohome brands.","The building is completed and handed over. Ownership certificates are issued."]',
		'2026-06-20'),
	('vina2', 'dd5a8289-a5cd-4fb4-8e69-582b065179fc', 7, 'Vina2 Panorama', 'Đê Đông area, Nhơn Bình, Quy Nhơn', 20, 'Apartments, studio to 3 bedrooms',
		'["A 20-floor riverside building in the Đê Đông area of Nhơn Bình.","It has a pool and a podium of shophouses. Homes range from studios to three bedrooms and look to the Hà Thanh river and the Thị Nại lagoon.","VINA2 built and developed the project. It was handed over from early 2024, and residents live there now."]',
		'2026-06-20');

INSERT INTO public_images (building_slug, id, position, src, kind, medium, alt, caption, credit, width, height, cover) VALUES
	('tms', 'aerial', 1, '/mfe/analytics/seed/tms/building.jpg', 'photo', 'photo',
		'Night aerial photo of Quy Nhơn. The TMS tower is lit red and stands behind the city beach, with a lagoon and hills beyond.',
		'The city at night, with the lit tower behind the beach.',
		'Image: developer’s materials', 1024, 720, 1),
	('q1', 'exterior', 1, '/mfe/analytics/seed/q1_tower/building.jpg', 'render', 'render',
		'Render of two tall towers with wavy white balconies beside a beach and a wide public square.',
		'The two towers beside Quy Nhơn beach and the square.',
		'Image: developer’s materials', 2560, 1574, 1),
	('q1', 'square', 2, '/mfe/analytics/seed/q1_tower/render.jpg', 'render', 'render',
		'Render of the same two towers from the landward side, with a round garden and the sea behind.',
		'The towers from above the road, with pools on the podium and on an upper floor.',
		'Image: developer’s materials', 1535, 1024, 0),
	('q1', 'interior', 3, '/mfe/analytics/seed/q1_tower/livingroom.jpg', 'interior', 'render',
		'Render of a living room with a sofa, a round dining table and a glass wall that looks to the sea.',
		'A planned living room with a view of the sea.',
		'Image: developer’s materials', 1200, 675, 0),
	('melody', 'exterior', 1, '/mfe/analytics/seed/melody/building.jpg', 'render', 'render',
		'Aerial render of two towers, marked Tropical and Flamenco and shown with a gold glow, near a long beach.',
		'The gold glow and the tower names are part of the developer’s image.',
		'Image: developer’s materials', 1900, 1476, 1),
	('triton', 'interior', 1, '/mfe/analytics/seed/triton/building.jpg', 'interior', 'ai',
		'Computer-generated living room with marble panels, a curved sofa and tall windows.',
		'It shows a mood, not a finished or planned apartment.',
		'Image: project marketing material, with the mark of an AI image tool', 1024, 695, 0),
	('calla', 'exterior', 1, '/mfe/analytics/seed/calla/building.jpg', 'render', 'render',
		'Render of a white tower with two angled wings at dusk, above a dark shop podium.',
		'The tower at dusk, beside a shopping centre.',
		'Image: developer’s materials', 1152, 648, 1),
	('calla', 'interior', 2, '/mfe/analytics/seed/calla/livingroom.jpg', 'interior', 'render',
		'Render of a narrow living room with a brown sofa, a small table, a plant and long curtains.',
		'A typical living room, as the developer drew it.',
		'Image: developer’s materials', 1024, 724, 0),
	('calla', 'plan-floor', 3, '/mfe/analytics/seed/calla/floorplan.png', 'plan', 'drawing',
		'Coloured plan of a typical floor with two wings of homes and the lifts in the corner between the wings.',
		'Most floors from 5 to 27. Colours show the home type: yellow has three bedrooms, pink and orange have two, and cream has one.',
		'Image: developer’s materials', 1024, 640, 0),
	('calla', 'plan-home', 4, '/mfe/analytics/seed/calla/unit_87m2.png', 'plan', 'drawing',
		'Plan and cutaway view of a home with three bedrooms, two bathrooms, a living room and a balcony.',
		'A typical home with three bedrooms and two bathrooms. The small key plan shows its place on the floor.',
		'Image: developer’s materials', 1024, 634, 0),
	('ecolife', 'aerial', 1, '/mfe/analytics/seed/ecolife/real.jpg', 'photo', 'photo',
		'Daytime aerial photo of a white tower on a city street, with a river, a bridge and a lagoon behind it.',
		'The completed tower and the Hà Thanh river. The logo belongs to the agency that published the photo.',
		'Image: developer’s materials, via quynhonhomes.vn', 1280, 720, 1),
	('ecolife', 'advert', 2, '/mfe/analytics/seed/ecolife/advert.jpg', 'render', 'render',
		'Advertising picture of the white tower against a painted sky with birds.',
		'A retouched picture, not a plain photo.',
		'Image: developer’s materials', 600, 556, 0),
	('ecolife', 'plan-floor', 3, '/mfe/analytics/seed/ecolife/floorplan.png', 'plan', 'drawing',
		'Coloured plan of a typical floor: a long corridor joins two mirrored blocks, CT1 and CT2.',
		'A typical floor with two joined blocks, CT1 and CT2. Colours mark the home types.',
		'Image: developer’s materials', 2349, 1084, 0),
	('vina2', 'river', 1, '/mfe/analytics/seed/vina2_panorama/river.jpg', 'render', 'render',
		'Render of a white tower with a rounded corner and a patterned dark podium, above a line of trees and water.',
		'The tower from across the water.',
		'Image: developer’s materials, via quynhonhomes.vn', 1134, 665, 1),
	('vina2', 'street', 2, '/mfe/analytics/seed/vina2_panorama/real.jpg', 'render', 'render',
		'Render of the tower from the street, with people, trees and a pond. An agency logo lies over the picture.',
		'The tower from the street. The logo belongs to the agency that published the image.',
		'Image: developer’s materials, via quynhonhomes.vn', 1995, 1026, 0),
	('vina2', 'plan-floor', 3, '/mfe/analytics/seed/vina2_panorama/floorplan.jpg', 'plan', 'drawing',
		'Coloured plan of a triangular floor with homes around a central core with lifts.',
		'Floors 5 to 16. Blue marks a studio, pink a one-bedroom home and green a two-bedroom home.',
		'Image: developer’s materials', 1024, 720, 0);
