.PHONY: services, pg_connect, pg_extentions, test_data, clean

services:
	docker compose up -d
	echo sleeping ...
	sleep 3
	make pg_extentions
	sleep 1
	diesel migration run	
	sleep 1
	make test_data

pg_connect:
	PGPASSWORD=er-scheduler psql -h localhost -p 5432 -U er-scheduler er_scheduler

pg_extentions:
	PGPASSWORD=er-scheduler psql -h localhost -p 5432 -U er-scheduler -d er_scheduler -f ./sql/add_extensions.sql

test_data:
	PGPASSWORD=er-scheduler psql -h localhost -p 5432 -U er-scheduler -d er_scheduler -f ./sql/create_test_data.sql

clean:
	docker compose down
