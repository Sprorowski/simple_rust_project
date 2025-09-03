# Production commands
restart:
	docker compose down
	docker compose up -d

build:
	docker compose build

logs:
	docker compose logs -f

# Development commands with live reload
dev-up:
	docker compose -f docker-compose.dev.yml up -d

dev-down:
	docker compose -f docker-compose.dev.yml down

dev-build:
	docker compose -f docker-compose.dev.yml build

dev-logs:
	docker compose -f docker-compose.dev.yml logs -f

dev-restart:
	docker compose -f docker-compose.dev.yml down
	docker compose -f docker-compose.dev.yml up -d

# Clean up development volumes
dev-clean:
	docker compose -f docker-compose.dev.yml down -v
	docker volume prune -f