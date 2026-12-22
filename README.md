Compose: 
docker compose up -d mongo
docker compose up -d redis
docker compose cp src/migrations/001_init_schema.js mongo:/tmp/001_init_schema.js
docker compose exec mongo mongosh --authenticationDatabase admin --username mongo_admin

Test* Migration inside mongosh
load("/tmp/001_init_schema.js");
db.getSiblingDB("portfolio").getCollectionNames();

Run app: 
Cargo run

Test release mode: 
cargo run --release
cargo run --bin RUST_API

enter mongo shell: 
docker compose exec mongo mongosh -u mongo_admin --authenticationDatabase admin -p

test connection; 
nc -vz 127.0.0.1 27017