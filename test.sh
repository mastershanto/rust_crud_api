#!/bin/bash

# Colors for output
GREEN='\033[0;32m'
BLUE='\033[0;34m'
RED='\033[0;31m'
NC='\033[0m' # No Color

BASE_URL="http://localhost:3000"

echo -e "${BLUE}=== CRUD API Testing Script ===${NC}\n"

# Test 1: Health Check
echo -e "${BLUE}1. Testing Health Check${NC}"
curl -s "$BASE_URL/health"
echo -e "\n\n"

# Test 2: Create User 1
echo -e "${BLUE}2. Creating User 1${NC}"
USER1=$(curl -s -X POST "$BASE_URL/api/users" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "John Doe",
    "email": "john@example.com",
    "age": 30
  }')
echo "$USER1" | jq '.'
USER1_ID=$(echo "$USER1" | jq -r '.id')
echo -e "User 1 ID: ${GREEN}$USER1_ID${NC}\n"

# Test 3: Create User 2
echo -e "${BLUE}3. Creating User 2${NC}"
USER2=$(curl -s -X POST "$BASE_URL/api/users" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Jane Smith",
    "email": "jane@example.com",
    "age": 28
  }')
echo "$USER2" | jq '.'
USER2_ID=$(echo "$USER2" | jq -r '.id')
echo -e "User 2 ID: ${GREEN}$USER2_ID${NC}\n"

# Test 4: Get User by ID
echo -e "${BLUE}4. Getting User by ID${NC}"
curl -s "$BASE_URL/api/users/$USER1_ID" | jq '.'
echo -e "\n"

# Test 5: List Users
echo -e "${BLUE}5. Listing Users (limit=10, offset=0)${NC}"
curl -s "$BASE_URL/api/users?limit=10&offset=0" | jq '.'
echo -e "\n"

# Test 6: Update User
echo -e "${BLUE}6. Updating User 1${NC}"
curl -s -X PUT "$BASE_URL/api/users/$USER1_ID" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "John Updated",
    "age": 31
  }' | jq '.'
echo -e "\n"

# Test 7: Test Validation Error (empty name)
echo -e "${BLUE}7. Testing Validation Error (empty name)${NC}"
curl -s -X POST "$BASE_URL/api/users" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "",
    "email": "test@example.com"
  }' | jq '.'
echo -e "\n"

# Test 8: Test Conflict Error (duplicate email)
echo -e "${BLUE}8. Testing Conflict Error (duplicate email)${NC}"
curl -s -X POST "$BASE_URL/api/users" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Duplicate",
    "email": "john@example.com"
  }' | jq '.'
echo -e "\n"

# Test 9: Test Not Found Error
echo -e "${BLUE}9. Testing Not Found Error${NC}"
curl -s "$BASE_URL/api/users/550e8400-e29b-41d4-a716-446655440000" | jq '.'
echo -e "\n"

# Test 10: Delete User
echo -e "${BLUE}10. Deleting User 2${NC}"
curl -s -X DELETE "$BASE_URL/api/users/$USER2_ID" -w "\nStatus: %{http_code}\n"
echo -e "\n"

# Test 11: Verify User is Deleted
echo -e "${BLUE}11. Verifying User is Deleted${NC}"
curl -s "$BASE_URL/api/users/$USER2_ID" | jq '.'
echo -e "\n"

echo -e "${GREEN}=== All Tests Completed ===${NC}"
