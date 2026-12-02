use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("projects", |table| {
            table.id();
            table.big_integer("remote_id").unique();
            table.string("slug").unique();
            table.string("name");
            table.string("repo").nullable();
            table.string("category").index();
            table.json("title");
            table.string("language").nullable();
            table.json("topics");
            table.json("versions");
            table.big_integer("stars").index();
            table.big_integer("downloads");
            table.string("downloads_label").nullable();
            table.string("license").nullable();
            table.string("github_url").nullable();
            table.string("packagist_url").nullable();
            table.string("npm_url").nullable();
            table.string("docs_url").nullable();
            table.string("demo_url").nullable();
            table.boolean("featured");
            table.boolean("mine");
            table.boolean("indexable");
            table.timestamp("published_at").nullable();
        })
        .await?;

    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("value").unique();
            table.json("labels");
            table.big_integer("projects");
        })
        .await
}
