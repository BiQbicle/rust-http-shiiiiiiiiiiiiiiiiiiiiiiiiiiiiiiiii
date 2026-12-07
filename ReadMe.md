yuhhhhh simple ahh rust api build in axum, tokio, serde, and anywho, and sqlx, simple crud application whcih handles an api which has books (that are in the sqlite database) handling async operations n shi

# Books API

## Quick start

From the project root, apply the SQLite migrations with the SQLx CLI, then start the server.

```sh
sqlx migrate run --database-url sqlite://books.db
cargo run
```

The API listens on `http://127.0.0.1:3000`. To browse the database in Beekeeper Studio, choose **SQLite** and open the project's `books.db`.

## Book routes

| Method | Path | Success |
| --- | --- | --- |
| `GET` | `/books` | `200 OK` with an array of books |
| `POST` | `/books` | `201 Created` with the new book and its ID |
| `DELETE` | `/books/{id}` | `204 No Content` |

Deleting a missing ID returns `404 Not Found`.

## Try it with curl

**Create a book.** SQLite assigns the ID.

```sh
curl -i http://127.0.0.1:3000/books \
  -H 'Content-Type: application/json' \
  -d '{"title":"Dune","author":"Frank Herbert"}'
```

**List books.** An empty table returns `[]`.

```sh
curl -i http://127.0.0.1:3000/books
```

**Delete the book you created.** Replace `1` with the ID from your POST response.

```sh
curl -i -X DELETE http://127.0.0.1:3000/books/1
```
