use orpheus_domain::{Album, AlbumId, Artist, ArtistId, CollectionLibrary, LibraryError};

/// Following artists and saving albums.
pub struct EditCollection<L> {
    library: L,
}

impl<L: CollectionLibrary> EditCollection<L> {
    pub fn new(library: L) -> Self {
        Self { library }
    }

    pub fn artists(&self) -> Result<Vec<Artist>, LibraryError> {
        self.library.followed_artists()
    }

    pub fn albums(&self) -> Result<Vec<Album>, LibraryError> {
        self.library.saved_albums()
    }

    pub fn follow(&mut self, artist: &Artist) -> Result<(), LibraryError> {
        self.library.follow_artist(artist)
    }

    pub fn unfollow(&mut self, artist: &ArtistId) -> Result<(), LibraryError> {
        self.library.unfollow_artist(artist)
    }

    pub fn save(&mut self, album: &Album) -> Result<(), LibraryError> {
        self.library.save_album(album)
    }

    pub fn remove(&mut self, album: &AlbumId) -> Result<(), LibraryError> {
        self.library.remove_album(album)
    }
}
