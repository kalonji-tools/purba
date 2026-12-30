import sqlite3
from contextlib import closing
from pathlib import Path


class Orders:
    def __init__(self, path: Path) -> None:
        self.path = path
        self.run("create table if not exists orders (id integer primary key, item text)")

    def run(self, sql: str, *values: object) -> list[tuple]:
        with closing(sqlite3.connect(self.path)) as db, db:
            return db.execute(sql, values).fetchall()

    def place(self, item: str) -> None:
        self.run("insert into orders (item) values (?)", item)

    def next(self) -> str:
        [(key, item)] = self.run("select id, item from orders order by id limit 1")
        self.run("delete from orders where id = ?", key)
        return item
