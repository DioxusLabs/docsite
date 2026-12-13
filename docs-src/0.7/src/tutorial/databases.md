# Working with Databases

Our HotDog app is coming together nicely! We implemented a very simple backend that saves the user's favorite dog images to a local "dogs.txt" file.

In practice, you will likely want to store data in a proper database. Modern databases are *much* more powerful than a text file!

If you already have a good understanding of databases, jump ahead to the [section where we integrate SQLite with HotDog](#adding-database-operations-to-hotdog).

## Choosing a Database

In today's age of app development, there are *many* databases to choose from, each with their own strengths, weaknesses, and tradeoffs to consider. For apps with just a few users, it is fine to select a "simpler" database that's easier to manage. For apps with many users, you might want to consider more advanced databases with additional tooling to meet stricter requirements.

Here is an incomplete list of databases and a short summary of each:

- [PostgreSQL](https://www.postgresql.org): Advanced database known for its powerful plugin system.
- [MySQL](https://www.mysql.com): World's most popular open source database good for all apps.
- [SQLite](https://www.sqlite.org): Simple file-based engine known for its reliability and embeddability.
- [Oracle](https://www.oracle.com/database/): Advanced commercial database known for its enterprise features.
- [Redis](http://redis.io): Simple key-value database known for its great performance.
- [MongoDB](https://www.mongodb.com/): A database ideal for data that doesn't fit into rows and columns.
- [SurrealDB](https://surrealdb.com/): A new "all-in-one" database that combines many models.
- [CockroachDB](https://www.cockroachlabs.com): Distributed SQL database designed for high-availability.
- [and many more](https://dev.to/shreyvijayvargiya/list-of-45-databases-in-the-world-57e8)!

There are many different types of databases, each good at different tasks. These might include:
- **Relational**: traditional row/column/table approach.
- **Document**: storing unstructured or loosely structured blobs of data.
- **Timeseries**: storing and querying lots of data that changes over time.
- **Graph**: querying data based on its connections to other data.
- **Key-value**: storing just key-value pairs - a fast concurrent HashMap.
- **In-memory**: designed for low-latency operations usually used as a cache.
- **Embedded**: a database that is shipped *inside* your app.

For most apps - unless you have specific requirements - we recommend a mainstream relational database like PostgreSQL or MySQL.

> 📣 PostgreSQL is currently a very interesting option: it can be extended to support time-series, vector, graph, search and geo-spatial data with plugins.

In some cases, you might want a database that's specific to *just one app instance* or the *user's machine*. In these cases, you'll want to use an embedded database like [SQLite](https://www.sqlite.org) or [RocksDB](https://rocksdb.org).

## Adding Database operations to HotDog

For *HotDog*, we're going to use SQLite. *HotDog* is a very simple app and will only ever have one user: you!

To add SQLite functionality to *HotDog*, we'll pull in the `rusqlite` crate. Note that `rusqlite` is only meant to be compiled on the server, so we'll feature gate it behind the `"server"` feature in our Cargo.toml.

```toml
[dependencies]
# ....
rusqlite = { version = "0.32.1", optional = true } # <--- add rusqlite

[features]
# ....
server = ["dioxus/server", "dep:rusqlite"] # <---- add dep:rusqlite
```

To connect to our database, we're going to use the `rusqlite::Connection`. Rusqlite connections are not thread-safe and must exist once-per-thread, so we'll need to wrap it in a thread_local.

When the connection is initialized, we'll execute a SQL statement to create the "dogs" table.

```rust
{{#include ../docs-router/src/doc_examples/guide_databases.rs:initialize_database}}
```

Now, in our `save_dog` server function, we can use SQL to insert the value into the database:

```rust
{{#include ../docs-router/src/doc_examples/guide_databases.rs:save_dog}}
```

Once the app is launched, you should see a "hotdog.db" file in your crate's directory. Let's save a few dog photos and then open the database in a database viewer. If all goes well, you should see the saved dog photos!

![Databaseview](/assets/06_docs/hotdog-db-view.mp4)

## Notes on Databases and Rust

While there are many database providers, Rust support can be limited. Rust is still a new choice for web development. In this section we'll provide our own (biased!) opinions on what libraries we recommend for interacting with databases.

It's also important to note that several libraries provide a higher-level abstraction over raw SQL. These are called *object-relational mappers (ORMs)*. Rust ORMs provide APIs for interacting with databases. We generally recommend sticking with SQL, but ORMs can make writing certain queries easier.

- [SQLx](https://github.com/launchbadge/sqlx): A straightforward yet large interface to PostgreSQL, MySQL, and SQLite.
- [SeaORM](https://github.com/SeaQL/sea-orm): An ORM built on top of Sqlx for deriving databases.
- [rusqlite](https://github.com/rusqlite/rusqlite): An intuitive SQLite interface with no special ORM magic.
- [rust-postgres](https://github.com/sfackler/rust-postgres): An interface to Postgres with an API similar to rusqlite.
- [Turbosql](https://github.com/trevyn/turbosql): A *very* terse interface to SQLite with automatic derives.

We aren't including libraries like [Diesel](http://diesel.rs) in this list since it seems that the Rust ecosystem has evolved towards newer projects with 1st-class async support.

There are many libraries we haven't tested yet, but might be worth checking out:

- [firebase-rs](https://github.com/emreyalvac/firebase-rs): Firebase client crate
- [postgrest-rs](https://github.com/supabase-community/postgrest-rs): Supabase client crate
- [mongo-rust-driver](https://github.com/mongodb/mongo-rust-driver): Official MongoDB client crate

## Choosing a Database Provider

While there are just a handful of databases you might consider for your app, there are many *database providers*, each with their own strengths and weaknesses. We are not sponsored by any of these providers - this is just a list of providers we have seen in use by Rust apps.

You *do not* need to use a database provider. These providers offer paid database hosting, though many have a free tier or support "scale-to-zero" to help you save money on small apps. You can also host and manage your own database.

Popular database providers:

- [GCP](https://cloud.google.com/products/databases): Provides AlloyDB (enterprise PostgreSQL), CloudSQL (MySQL, PostgreSQL), and more.
- [AWS](https://aws.amazon.com/products/databases/): Provides RDS, Aurora, DynamoDB, and more.
- [PlanetScale](https://planetscale.com): Reliable MySQL-compatible database with sharding designed for scale.
- [Firebase](https://firebase.google.com): Google's comprehensive real-time database designed for rapid app development.
- [Supabase](https://supabase.com): Hosted Postgres known for its great dashboard and tooling.
- [Neon](https://neon.tech): Hosted Postgres that separates compute and storage for scale-to-zero apps.

For SQLite:

- [LiteFS](https://fly.io/docs/litefs/): A distributed SQLite sync engine designed to be used with Fly.io
- [Turso](https://turso.tech): A "multi-tenant" SQLite provider that maintains one isolated database per user

The "scale-to-zero" relational solutions:

- [AWS Aurora](https://aws.amazon.com/rds/aurora/)
- [LiteFS](https://fly.io/docs/litefs/)

We don't suggest any particular database provider.

- If you have lots of free cloud credits, consider AWS/GCP/Azure.
- If you want Postgres with a good dashboard, consider Supabase or Neon.
- If you want a simple experience, consider Turso or LiteFS.
