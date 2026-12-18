-- Radio ou épisode dans le lecteur : retrouvé à la prochaine ouverture (larevuegeek/rustmusic-desktop#110).
ALTER TABLE queue_state ADD COLUMN radio_url TEXT;
ALTER TABLE queue_state ADD COLUMN episode_id INTEGER;
