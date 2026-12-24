/// The kind of a document.
#[typeshare]
#[serde(rename_all = "snake_case")]
pub enum DocumentType {
    PodcastEpisode,
    Podcast,
    PDF,
    URL,
}
