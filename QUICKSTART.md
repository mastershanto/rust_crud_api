# Quick Start Guide

## 30-Second Setup

### Option 1: Local Development (Recommended for Development)

```bash
# 1. Start PostgreSQL
brew services start postgresql@15

# 2. Create database
createdb crud_api

# 3. Run the application
cd /Users/masterShanto/developments/rust_developement/rust_crud_api
cargo run

# 4. In another terminal, test the API
./test.sh
```

### Option 2: Docker (Recommended for Production)

```bash
# 1. Build and run with Docker Compose
cd /Users/masterShanto/developments/rust_developement/rust_crud_api
docker-compose up --build

# 2. In another terminal, test the API
./test.sh
```

## Project is Production-Ready! ✅

Your enterprise-grade CRUD API is complete with:

✅ **Clean Architecture** - Domain, Application, Infrastructure, Presentation layers  
✅ **Type-Safe** - Rust's type system prevents common errors  
✅ **Error Handling** - Comprehensive error handling with proper HTTP status codes  
✅ **Validation** - Input validation at service layer  
✅ **Async/Await** - Built on Tokio for high performance  
✅ **Database** - PostgreSQL with SQLx for type-safe queries  
✅ **Logging** - Structured logging with tracing  
✅ **CORS** - Cross-origin resource sharing enabled  
✅ **Pagination** - Efficient list retrieval  
✅ **Docker** - Production-ready Docker setup  

## Key Files

| File | Purpose |
|------|---------|
| `src/main.rs` | Application entry point |
| `src/error.rs` | Centralized error handling |
| `src/domain/models.rs` | Business entities |
| `src/domain/repositories.rs` | Data access abstraction |
| `src/application/services.rs` | Business logic |
| `src/application/dto.rs` | Request/Response DTOs |
| `src/infrastructure/database.rs` | Database connection & migrations |
| `src/infrastructure/postgres_repository.rs` | Repository implementation |
| `src/presentation/handlers.rs` | HTTP handlers |
| `src/presentation/routes.rs` | API routes |
| `README.md` | Detailed documentation |
| `ARCHITECTURE.md` | Architecture details |

## API Summary

```
# Health Check
GET /health

# Users CRUD
POST   /api/users              # Create
GET    /api/users              # List (paginated)
GET    /api/users/:id          # Read
PUT    /api/users/:id          # Update
DELETE /api/users/:id          # Delete
```

## Example Usage

```bash
# Create a user
curl -X POST http://localhost:3000/api/users \
  -H "Content-Type: application/json" \
  -d '{"name":"John Doe","email":"john@example.com","age":30}'

# List users
curl http://localhost:3000/api/users?limit=10&offset=0

# Get specific user
curl http://localhost:3000/api/users/{id}

# Update user
curl -X PUT http://localhost:3000/api/users/{id} \
  -H "Content-Type: application/json" \
  -d '{"name":"Updated Name"}'

# Delete user
curl -X DELETE http://localhost:3000/api/users/{id}
```

## Troubleshooting

### PostgreSQL Connection Failed
```bash
# Start PostgreSQL
brew services start postgresql@15

# Verify it's running
brew services list

# Create database if missing
createdb crud_api
```

### Port Already in Use
```bash
# Use different port
SERVER_PORT=3001 cargo run
```

### Database Migration Error
```bash
# Reset database
dropdb crud_api
createdb crud_api
cargo run  # Will recreate schema
```

## Configuration

Edit `.env` to customize:
```env
DATABASE_URL=postgres://postgres:postgres@localhost:5432/crud_api
SERVER_PORT=3000
SERVER_HOST=0.0.0.0
LOG_LEVEL=info
ENV=development
```

## Next Steps

1. **Local Testing**: Run `./test.sh` to verify everything works
2. **Review Architecture**: Read `ARCHITECTURE.md` for detailed design
3. **Customize**: Modify for your specific requirements
4. **Add Features**: Extend with authentication, authorization, etc.
5. **Deploy**: Use Docker Compose for production deployment

## Useful Commands

```bash
# Development with debug logs
RUST_LOG=rust_crud_api=debug cargo run

# Format code
cargo fmt

# Lint code
cargo clippy

# Build production binary
cargo build --release

# Run release binary
./target/release/rust_crud_api

# Run all tests
cargo test

# Check compilation
cargo check
```

## What's Included

### Layers
- ✅ Domain Layer (Entities & Traits)
- ✅ Application Layer (Services & DTOs)
- ✅ Infrastructure Layer (Database & Repository)
- ✅ Presentation Layer (Handlers & Routes)

### Features
- ✅ CRUD Operations
- ✅ Pagination
- ✅ Input Validation
- ✅ Error Handling
- ✅ Logging
- ✅ Docker Support
- ✅ Database Migrations
- ✅ CORS Support

### Technologies
- ✅ Axum (Web Framework)
- ✅ Tokio (Async Runtime)
- ✅ SQLx (Type-Safe Queries)
- ✅ PostgreSQL (Database)
- ✅ Serde (Serialization)
- ✅ Tracing (Logging)
- ✅ Docker & Docker Compose

## Performance Notes

- Connection pooling: 5 concurrent connections
- Request/Response: JSON with serde
- Pagination: Offset-based with limit cap at 100
- Database: Type-checked queries at compile time
- Async: Non-blocking I/O for high concurrency

## Security Features

- ✅ SQL Injection Prevention (SQLx parameterized queries)
- ✅ CORS Support
- ✅ Input Validation
- Ready for: JWT, Rate Limiting, HTTPS

## Support Resources

- [Rust Book](https://doc.rust-lang.org/book/)
- [Axum Framework](https://github.com/tokio-rs/axum)
- [Tokio Runtime](https://tokio.rs/)
- [SQLx Documentation](https://github.com/sqlx-rs/sqlx)
- [PostgreSQL Docs](https://www.postgresql.org/docs/)

---

**Your API is ready to use! Start with:** `cargo run`
