# Rust CRUD API - Enterprise Grade Backend

A production-ready CRUD API backend built with Rust, Axum, and Tokio following clean architecture principles.

## Architecture

The project follows a **Clean Architecture** pattern with clear separation of concerns:

```
src/
├── domain/              # Business logic & entities
│   ├── models.rs        # Domain models (User)
│   └── repositories.rs  # Repository trait
├── application/         # Use cases & business rules
│   ├── dto.rs           # Data Transfer Objects
│   └── services.rs      # Business logic services
├── infrastructure/      # External dependencies
│   ├── database.rs      # Database connection & migrations
│   └── postgres_repository.rs  # Repository implementation
├── presentation/        # API layer
│   ├── handlers.rs      # HTTP request handlers
│   └── routes.rs        # Route definitions
├── error.rs             # Centralized error handling
└── main.rs              # Application entry point
```

## Features

- ✅ **Clean Architecture** - Clear separation of concerns (Domain, Application, Infrastructure, Presentation)
- ✅ **Async/Await** - Built on Tokio for high performance
- ✅ **Type-Safe Database** - SQLx with compile-time query verification
- ✅ **Error Handling** - Centralized error handling with proper HTTP status codes
- ✅ **Validation** - Input validation in service layer
- ✅ **Logging** - Structured logging with tracing
- ✅ **Database Migrations** - Automatic schema creation on startup
- ✅ **CORS Support** - Cross-origin resource sharing enabled
- ✅ **Pagination** - List endpoint with limit and offset

## Setup

### Prerequisites

- Rust 1.70+
- PostgreSQL 12+

### Installation

1. **Clone the repository**
   ```bash
   cd /Users/masterShanto/developments/rust_developement/rust_crud_api
   ```

2. **Install Rust** (if not already installed)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

3. **Setup PostgreSQL**
   ```bash
   # macOS
   brew install postgresql@15
   brew services start postgresql@15

   # Create database
   createdb crud_api

   # Create user (optional)
   createuser -P postgres
   ```

4. **Configure environment**
   ```bash
   # .env is already created with defaults
   # Update DATABASE_URL if needed
   cat .env
   ```

5. **Build the project**
   ```bash
   cargo build --release
   ```

6. **Run the application**
   ```bash
   cargo run
   ```

## API Endpoints

### 1. Create User (POST)
```
POST /api/users
Content-Type: application/json

{
  "name": "John Doe",
  "email": "john@example.com",
  "age": 30
}
```

**Response (201 Created):**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "name": "John Doe",
  "email": "john@example.com",
  "age": 30,
  "created_at": "2026-01-22T10:30:00Z",
  "updated_at": "2026-01-22T10:30:00Z"
}
```

### 2. Get User (GET)
```
GET /api/users/{id}
```

**Response (200 OK):**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "name": "John Doe",
  "email": "john@example.com",
  "age": 30,
  "created_at": "2026-01-22T10:30:00Z",
  "updated_at": "2026-01-22T10:30:00Z"
}
```

### 3. List Users (GET with Pagination)
```
GET /api/users?limit=10&offset=0
```

**Response (200 OK):**
```json
{
  "data": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "name": "John Doe",
      "email": "john@example.com",
      "age": 30,
      "created_at": "2026-01-22T10:30:00Z",
      "updated_at": "2026-01-22T10:30:00Z"
    }
  ],
  "total": 1,
  "page": 1,
  "limit": 10
}
```

### 4. Update User (PUT)
```
PUT /api/users/{id}
Content-Type: application/json

{
  "name": "Jane Doe",
  "email": "jane@example.com",
  "age": 31
}
```

**Response (200 OK):**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "name": "Jane Doe",
  "email": "jane@example.com",
  "age": 31,
  "created_at": "2026-01-22T10:30:00Z",
  "updated_at": "2026-01-22T10:35:00Z"
}
```

### 5. Delete User (DELETE)
```
DELETE /api/users/{id}
```

**Response (204 No Content)**

### 6. Health Check (GET)
```
GET /health
```

**Response (200 OK):**
```
OK
```

## Error Responses

### 400 Bad Request
```json
{
  "error": "Invalid input: Name cannot be empty",
  "status": 400
}
```

### 404 Not Found
```json
{
  "error": "Resource not found",
  "status": 404
}
```

### 409 Conflict
```json
{
  "error": "Resource already exists",
  "status": 409
}
```

### 500 Internal Server Error
```json
{
  "error": "Internal server error",
  "status": 500
}
```

## Testing with cURL

```bash
# Create a user
curl -X POST http://localhost:3000/api/users \
  -H "Content-Type: application/json" \
  -d '{"name":"John Doe","email":"john@example.com","age":30}'

# Get user
curl http://localhost:3000/api/users/550e8400-e29b-41d4-a716-446655440000

# List users
curl http://localhost:3000/api/users?limit=10&offset=0

# Update user
curl -X PUT http://localhost:3000/api/users/550e8400-e29b-41d4-a716-446655440000 \
  -H "Content-Type: application/json" \
  -d '{"name":"Jane Doe","age":31}'

# Delete user
curl -X DELETE http://localhost:3000/api/users/550e8400-e29b-41d4-a716-446655440000

# Health check
curl http://localhost:3000/health
```

## Project Structure Explanation

### Domain Layer (`src/domain/`)
- **models.rs**: Core business entities (`User`)
- **repositories.rs**: Abstract repository trait defining storage contracts

**Why**: Keeps business logic independent of implementation details.

### Application Layer (`src/application/`)
- **dto.rs**: Data Transfer Objects for API requests/responses
- **services.rs**: Business logic, validation, and orchestration

**Why**: Implements use cases and business rules independently of infrastructure.

### Infrastructure Layer (`src/infrastructure/`)
- **database.rs**: Database connection pooling and schema management
- **postgres_repository.rs**: Concrete repository implementation

**Why**: Encapsulates external dependencies (database, third-party services).

### Presentation Layer (`src/presentation/`)
- **handlers.rs**: HTTP request handlers
- **routes.rs**: Route definitions and middleware setup

**Why**: Handles HTTP concerns separately from business logic.

### Error Handling (`src/error.rs`)
Centralized error handling with proper HTTP status code mapping.

## Development Commands

```bash
# Build
cargo build

# Run with logs
RUST_LOG=rust_crud_api=debug cargo run

# Run tests
cargo test

# Format code
cargo fmt

# Lint
cargo clippy

# Build release
cargo build --release

# Run release binary
./target/release/rust_crud_api
```

## Environment Variables

```env
DATABASE_URL=postgres://postgres:postgres@localhost:5432/crud_api
SERVER_PORT=3000
SERVER_HOST=0.0.0.0
LOG_LEVEL=info
ENV=development
```

## Database Schema

```sql
CREATE TABLE users (
  id UUID PRIMARY KEY,
  name VARCHAR(255) NOT NULL,
  email VARCHAR(255) NOT NULL UNIQUE,
  age INT,
  created_at TIMESTAMP NOT NULL,
  updated_at TIMESTAMP NOT NULL
);
```

## Best Practices Implemented

1. **Layered Architecture**: Clear separation of concerns
2. **Repository Pattern**: Database access abstraction
3. **Service Layer**: Business logic centralization
4. **Error Handling**: Type-safe error management
5. **Validation**: Input validation at service layer
6. **Async/Await**: Non-blocking I/O with Tokio
7. **Type Safety**: Compile-time guarantees with Rust
8. **Logging**: Structured logging for debugging
9. **CORS**: Cross-origin resource sharing support
10. **Pagination**: Efficient list retrieval

## Production Checklist

- [ ] Set up proper database backup strategy
- [ ] Configure PostgreSQL connection pooling for production
- [ ] Set `ENV=production` in production environment
- [ ] Use strong database credentials
- [ ] Configure CORS for specific domains
- [ ] Set up monitoring and alerting
- [ ] Implement rate limiting
- [ ] Add authentication/authorization
- [ ] Use environment secrets management
- [ ] Configure logging aggregation
- [ ] Set up CI/CD pipeline
- [ ] Add integration tests

## Common Issues & Solutions

### Database Connection Refused
```bash
# Make sure PostgreSQL is running
brew services start postgresql@15

# Check if database exists
psql -l
```

### Port Already in Use
```bash
# Change SERVER_PORT in .env or use:
SERVER_PORT=3001 cargo run
```

### Migration Errors
- Delete the database and recreate: `dropdb crud_api && createdb crud_api`
- Run the application again to recreate schema

## License

MIT

## Author

Created with enterprise-grade architecture best practices in Rust.
