use laravel::http::middleware::LimitBody;
use laravel::prelude::*;

use crate::http::handlers::{
    backups, calibration_sheets, calibrations, card_answers, card_exports, card_formats, card_tags, cards, deck_cards,
    decks, design_artworks, design_faces, design_previews, design_templates, designs, fact_check_prompts,
    import_commits, imports, new_question_prompts, paper_sizes, print_files, print_runs, printer_profiles, reprints,
    sample_sheets,
};

pub fn routes(route: &mut Router) {
    route.get("/", async || redirect!(cards::index));

    route.get("/cards", cards::index);
    route.get("/cards/create", cards::create);
    route.post("/cards", cards::store);
    route.get("/cards/{card}/edit", cards::edit);
    route.put("/cards/{card}", cards::update);
    route.get("/cards/{card}/answer", card_answers::show);
    route.post("/card-tags", card_tags::store);
    route.get("/card-export", card_exports::show);

    route.get("/imports/create", imports::create);
    route
        .post("/imports", imports::store)
        .middleware(LimitBody::megabytes(10));
    route.get("/imports/{import}", imports::show);
    route.delete("/imports/{import}", imports::destroy);
    route.post("/imports/{import}/commit", import_commits::store);

    route.get("/prompts", async || redirect!(new_question_prompts::show));
    route.get("/prompts/new-questions", new_question_prompts::show);
    route.get("/prompts/fact-check", fact_check_prompts::show);

    route.get("/decks", decks::index);
    route.post("/decks", decks::store);
    route.get("/decks/{deck}", decks::show);
    route.put("/decks/{deck}", decks::update);
    route.delete("/decks/{deck}", decks::destroy);
    route.post("/decks/{deck}/cards", deck_cards::store);
    route.put("/decks/{deck}/cards", deck_cards::update);
    route.delete("/decks/{deck}/cards/{card}", deck_cards::destroy);

    route.get("/backup", backups::show);

    route.get("/designs", designs::index);
    route.post("/designs", designs::store);
    route.get("/designs/{design}/edit", designs::edit);
    route.put("/designs/{design}", designs::update);
    route.delete("/designs/{design}", designs::destroy);
    route.put("/designs/{design}/faces/{side}", design_faces::update);
    route
        .post("/designs/{design}/artwork/{side}", design_artworks::store)
        .middleware(LimitBody::megabytes(22));
    route.delete("/designs/{design}/artwork/{side}", design_artworks::destroy);
    route.get("/designs/{design}/preview/{side}", design_previews::show);
    route.get("/design-template/{format}", design_templates::show);

    route.get("/prints", print_runs::index);
    route.get("/prints/create", print_runs::create);
    route.post("/prints", print_runs::store);
    route.get("/prints/{print_run}", print_runs::show);
    route.put("/prints/{print_run}", print_runs::update);
    route.post("/prints/{print_run}/reprint", reprints::store);
    route.get("/prints/{print_run}/files/{sides}", print_files::show);

    route.get("/papers", paper_sizes::index);
    route.post("/papers", paper_sizes::store);
    route.delete("/papers/{paper_size}", paper_sizes::destroy);

    route.put("/card-format", card_formats::update);

    route.get("/printers", printer_profiles::index);
    route.get("/printers/create", printer_profiles::create);
    route.post("/printers", printer_profiles::store);
    route.get("/printers/{printer_profile}/edit", printer_profiles::edit);
    route.put("/printers/{printer_profile}", printer_profiles::update);
    route.delete("/printers/{printer_profile}", printer_profiles::destroy);
    route.get("/printers/{printer_profile}/calibration", calibrations::create);
    route.post("/printers/{printer_profile}/calibration", calibrations::store);
    route.get(
        "/printers/{printer_profile}/calibration-sheet/{sides}",
        calibration_sheets::show,
    );
    route.get("/printers/{printer_profile}/sample-sheet/{sides}", sample_sheets::show);

    route.fallback(async || laravel::abort(404));
}
