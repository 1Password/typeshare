package com.agilebits.onepassword

import kotlinx.serialization.Serializable
import kotlinx.serialization.SerialName

/// The kind of a document.
@Serializable
enum class DocumentType(val string: String) {
	@SerialName("podcast_episode")
	PodcastEpisode("podcast_episode"),
	@SerialName("podcast")
	Podcast("podcast"),
	@SerialName("p_d_f")
	PDF("p_d_f"),
	@SerialName("u_r_l")
	URL("u_r_l"),
}

