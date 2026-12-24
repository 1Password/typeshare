import Foundation

/// The kind of a document.
public enum DocumentType: String, Codable {
	case podcastEpisode = "podcast_episode"
	case podcast
	case pdf = "p_d_f"
	case url = "u_r_l"
}
