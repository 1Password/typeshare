package com.agilebits

package onepassword {

// The kind of a document.
sealed trait DocumentType {
	def serialName: String
}
object DocumentType {
	case object PodcastEpisode extends DocumentType {
		val serialName: String = "podcast_episode"
	}
	case object Podcast extends DocumentType {
		val serialName: String = "podcast"
	}
	case object PDF extends DocumentType {
		val serialName: String = "p_d_f"
	}
	case object URL extends DocumentType {
		val serialName: String = "u_r_l"
	}
}

}
