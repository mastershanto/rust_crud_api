# Rust CRUD API - Architecture & Implementation Guide

## Overview

This is a production-ready CRUD API built with Rust using industry best practices and enterprise-grade clean architecture. The project demonstrates proper separation of concerns, error handling, validation, and async programming.

## Architecture Layers

### 1. **Domain Layer** (`src/domain/`)
The innermost layer containing business logic and entities.

**Files:**
- `models.rs` - Core domain models (User entity)
- `repositories.rs` - Repository trait (abstraction)

**Key Points:**
- No dependencies on external frameworks
- Pure business logic
- Framework-agnostic
- Highly testable

**Example:**
```rust
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub age: Option<i32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
```

### 2. **Application Layer** (`src/application/`)
Use cases and business rules orchestration.

**Files:**
- `dto.rs` - Data Transfer Objects for API contracts
- `services.rs` - Business logic services

**Key Points:**
- Implements use cases
- Validates inputs
- Orchestrates domain and infrastructure
- No HTTP concerns

**Example:**
```rust
pub async fn create_user(&self, name: String, email: String, age: Option<i32>) -> Result<User> {
    // Validation
    if name.is_empty() {
        return Err(AppError::ValidationError("Name cannot be empty".to_string()));
    }
    
    // Business logic
    let user = User::new(name, email, age);
    self.repository.create(&user).await
}
```

### 3. **Infrastructure Layer** (`src/infrastructure/`)
External dependencies and implementations.

**Files:**
- `database.rs` - Database connection and migrations
- `postgres_repository.rs` - Repository implementation

**Key Points:**
- Database connections
- External API calls
- File system operations
- Concrete implementations of abstractions

**Example:**
```rust
#[async_trait]
impl UserRepository for PostgresUserRepository {
    async fn create(&self, user: &User) -> Result<User> {
        sqlx::query_as::<_, User>(...)
            .bind(user.id)
            // ...
            .fetch_one(&self.pool)
            .await
    }
}
```

### 4. **Presentation Layer** (`src/presentation/`)
HTTP API layer and request/response handling.

**Files:**
- `handlers.rs` - HTTP request handlers
- `routes.rs` - Route definitions

**Key Points:**
- HTTP handlers
- Route definitions
- No business logic
- Delegates to services

**Example:**
```rust
pub async fn create_user(
    State(state): State<AppState>,
    Json(req): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<UserResponse>)> {
    let user = state.user_service.create_user(req.name, req.email, req.age).await?;
    Ok((StatusCode::CREATED, Json(user.into())))
}
```

### 5. **Error Handling** (`src/error.rs`)
Centralized error handling with HTTP response mapping.

**Key Features:**
- Type-safe error handling
- Automatic HTTP status code mapping
- JSON error responses
- Error logging

## Data Flow

```
┌──────────────────────────────────────────────────────────────┐
│                    HTTP Request                              │
└────────────────────────────┬─────────────────────────────────┘
                             │
                             ▼
                   ┌─────────────────┐
                   │ Presentation    │  (routes.rs, handlers.rs)
                   │ Layer           │
                   └────────┬────────┘
                            │
                            ▼
                   ┌─────────────────┐
                   │ Application     │  (services.rs, dto.rs)
                   │ Layer           │
                   └────────┬────────┘
                            │
                            ▼
                   ┌─────────────────┐
                   │ Domain          │  (models.rs, repositories.rs)
                   │ Layer           │
                   └────────┬────────┘
                            │
                            ▼
                   ┌─────────────────┐
                   │ Infrastructure  │  (postgres_repository.rs, database.rs)
                   │ Layer           │
                   └────────┬────────┘
                            │
                            ▼
                   ┌─────────────────┐
                   │ PostgreSQL      │
                   │ Database        │
                   └─────────────────┘
```

## Design Patterns

### 1. **Repository Pattern**
Abstraction for data access layer:

```rust
#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create(&self, user: &User) -> Result<User>;
    async fn get_by_id(&self, id: Uuid) -> Result<User>;
    async fn list(&self, limit: i32, offset: i32) -> Result<(Vec<User>, i64)>;
    async fn update(&self, id: Uuid, user: &User) -> Result<User>;
    async fn delete(&self, id: Uuid) -> Result<()>;
}
```

**Benefits:**
- Easy to test (mock repository)
- Database independence
- Single responsibility

### 2. **Service Layer Pattern**
Business logic encapsulation:

```rust
pub struct UserService {
    repository: std::sync::Arc<dyn UserRepository>,
}

impl UserService {
    pub async fn create_user(&self, name: String, email: String, age: Option<i32>) -> Result<User> {
        // Validation
        // Business logic
        // Repository call
    }
}
```

**Benefits:**
- Separation of concerns
- Reusable business logic
- Easy testing

### 3. **Dependency Injection**
Using Arc for shared ownership:

```rust
let repository = Arc::new(PostgresUserRepository::new(pool));
let user_service = Arc::new(UserService::new(repository));

let app_state = AppState {
    user_service: user_service.clone(),
};
```

**Benefits:**
- Flexible architecture
- Easy mocking
- Clear dependencies

### 4. **DTO Pattern**
Data Transfer Objects for API contracts:

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUserRequest {
    pub name: String,
    pub email: String,
    pub age: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub age: Option<i32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
```

**Benefits:**
- API versioning independence
- Input/output validation
- Type safety

## Key Technologies

### Core Framework
- **Axum**: Fast, ergonomic web framework
- **Tokio**: Async runtime for high concurrency

### Database
- **SQLx**: Type-safe SQL queries with compile-time verification
- **PostgreSQL**: Production-grade relational database

### Error Handling
- **thiserror**: Ergonomic error types
- **anyhow**: Flexible error handling

### Async
- **async-trait**: Async traits support

### Others
- **serde**: JSON serialization/deserialization
- **chrono**: DateTime handling
- **uuid**: Unique ID generation
- **tracing**: Structured logging

## Running the Application

### Prerequisites
```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install PostgreSQL
brew install postgresql@15
brew services start postgresql@15

# Create database
createdb crud_api
```

### Development Mode
```bash
# Install dependencies and run
cargo run

# With debug logging
RUST_LOG=rust_crud_api=debug cargo run
```

### Production Mode
```bash
# Build release binary
cargo build --release

# Run release binary
./target/release/rust_crud_api
```

### Using Docker
```bash
# Build and run with Docker Compose
docker-compose up --build

# Stop services
docker-compose down
```

## API Endpoints Reference

### Users API
```
POST   /api/users              # Create user
GET    /api/users              # List users (paginated)
GET    /api/users/{id}         # Get user by ID
PUT    /api/users/{id}         # Update user
DELETE /api/users/{id}         # Delete user
```

### Health Check
```
GET    /health                 # Health check
```

## Testing

### Automated Testing Script
```bash
./test.sh
```

### Manual Testing with cURL

**Create:**
```bash
curl -X POST http://localhost:3000/api/users \
  -H "Content-Type: application/json" \
  -d '{"name":"John Doe","email":"john@example.com","age":30}'
```

**Read:**
```bash
curl http://localhost:3000/api/users/550e8400-e29b-41d4-a716-446655440000
```

**Update:**
```bash
curl -X PUT http://localhost:3000/api/users/550e8400-e29b-41d4-a716-446655440000 \
  -H "Content-Type: application/json" \
  -d '{"name":"Updated Name"}'
```

**Delete:**
```bash
curl -X DELETE http://localhost:3000/api/users/550e8400-e29b-41d4-a716-446655440000
```

**List:**
```bash
curl "http://localhost:3000/api/users?limit=10&offset=0"
```

## Error Handling Strategy

### Error Types
- **Validation Error (400)**: Invalid input data
- **Not Found (404)**: Resource doesn't exist
- **Conflict (409)**: Resource already exists
- **Database Error (500)**: Database operation failed
- **Unauthorized (401)**: Missing authentication
- **Forbidden (403)**: Insufficient permissions

### Example Error Response
```json
{
  "error": "Invalid input: Name cannot be empty",
  "status": 400
}
```

## Validation Strategy

### Input Validation
Performed at service layer:

```rust
if name.is_empty() {
    return Err(AppError::ValidationError("Name cannot be empty".to_string()));
}

if email.is_empty() || !email.contains('@') {
    return Err(AppError::ValidationError("Invalid email format".to_string()));
}

if let Some(age_val) = age {
    if age_val < 0 || age_val > 150 {
        return Err(AppError::ValidationError("Age must be between 0 and 150".to_string()));
    }
}
```

## Database Design

### Table: users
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

### Indexing Strategy
- `id`: Primary key (automatic index)
- `email`: Unique constraint (automatic index)
- Consider adding index on `created_at` for sorting

## Performance Considerations

### Connection Pooling
- Max connections: 5 (configurable)
- Acquire timeout: 30 seconds
- Suitable for small to medium deployments

### Query Optimization
- SQLx compile-time query verification
- Prepared statements (SQLx handles this)
- Pagination for list operations

### Pagination
- Default limit: 10
- Maximum limit: 100
- Offset-based pagination

## Security Considerations

### Implemented
- ✅ SQL injection prevention (SQLx parameterized queries)
- ✅ CORS support (configurable)
- ✅ Input validation

### To Add
- [ ] Authentication (JWT)
- [ ] Authorization (Role-based access)
- [ ] Rate limiting
- [ ] HTTPS (TLS)
- [ ] Request size limits
- [ ] API versioning

## Logging

### Enabled Logging
- Startup messages
- Database operations
- Error details
- Request/response (with tower-http)

### Configuration
```env
LOG_LEVEL=info    # Can be: debug, info, warn, error
```

### Using Structured Logging
```rust
tracing::info!("Server listening on http://{}", addr);
tracing::error!("Database error: {}", e);
tracing::debug!("Creating user with email: {}", email);
```

## Code Quality Tools

### Formatting
```bash
cargo fmt
```

### Linting
```bash
cargo clippy
```

### Testing
```bash
cargo test
```

## Deployment Checklist

- [ ] Use environment variables for configuration
- [ ] Set proper database credentials
- [ ] Configure connection pooling for production
- [ ] Enable structured logging
- [ ] Set up database backups
- [ ] Configure CORS for your domain
- [ ] Implement rate limiting
- [ ] Add monitoring/alerting
- [ ] Use HTTPS in production
- [ ] Implement authentication
- [ ] Set up CI/CD pipeline
- [ ] Add health check endpoint monitoring

## File Structure Summary

```
rust_crud_api/
├── src/
│   ├── domain/              # Business logic
│   │   ├── models.rs
│   │   ├── repositories.rs
│   │   └── mod.rs
│   ├── application/         # Use cases
│   │   ├── dto.rs
│   │   ├── services.rs
│   │   └── mod.rs
│   ├── infrastructure/      # External deps
│   │   ├── database.rs
│   │   ├── postgres_repository.rs
│   │   └── mod.rs
│   ├── presentation/        # HTTP API
│   │   ├── handlers.rs
│   │   ├── routes.rs
│   │   └── mod.rs
│   ├── error.rs             # Error handling
│   ├── main.rs              # Entry point
│   └── lib.rs
├── migrations/              # SQL migrations
├── Cargo.toml               # Dependencies
├── .env                     # Environment config
├── Dockerfile               # Docker image
├── docker-compose.yml       # Docker orchestration
├── test.sh                  # Testing script
├── README.md                # Quick start
└── ARCHITECTURE.md          # This file
```

## Conclusion

This project demonstrates industry best practices for building scalable, maintainable APIs in Rust. The clean architecture approach ensures:

- **Maintainability**: Clear separation of concerns
- **Testability**: Easy to mock and test components
- **Scalability**: Ready for growth and changes
- **Reliability**: Type safety and error handling
- **Performance**: Async/await and connection pooling

For questions or improvements, refer to the code comments and the Cargo.toml documentation.
