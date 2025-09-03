restart:
	docker compose down
	docker compose up -d

build:
	docker compose build

logs:
	docker compose logs -f