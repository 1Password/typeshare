from __future__ import annotations

from enum import Enum


class DocumentType(str, Enum):
    """
    The kind of a document.
    """
    PODCASTEPISODE = "podcast_episode"
    PODCAST = "podcast"
    PDF = "p_d_f"
    URL = "u_r_l"
