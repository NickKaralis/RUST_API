Compose: 
docker compose up -d mongo
docker compose cp src/migrations/001_init_schema.js mongo:/tmp/001_init_schema.js
docker compose exec mongo mongosh --authenticationDatabase admin --username mongo_admin


Migration inside mongosh
load("/tmp/001_init_schema.js");
db.getSiblingDB("portfolio").getCollectionNames();