package proto

import "encoding/json"

// The kind of a document.
type DocumentType string
const (
	DocumentTypePodcastEpisode DocumentType = "podcast_episode"
	DocumentTypePodcast DocumentType = "podcast"
	DocumentTypePDF DocumentType = "p_d_f"
	DocumentTypeURL DocumentType = "u_r_l"
)
