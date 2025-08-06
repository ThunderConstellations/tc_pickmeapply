use eframe::egui;
use crate::app::state::{AppState, Tab};

pub fn render_gui(ctx: &egui::Context, state: &mut AppState) {
    egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.button("Settings").clicked() {
                    state.show_settings = true;
                }
                if ui.button("Exit").clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            
            ui.menu_button("Help", |ui| {
                if ui.button("About").clicked() {
                    state.show_about = true;
                }
            });
        });
    });
    
    egui::TopBottomPanel::bottom("bottom_panel").show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.label("TC_PickMeApply - Automated Job Application Tool");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("v{}", env!("CARGO_PKG_VERSION")));
            });
        });
    });
    
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut state.current_tab, Tab::Dashboard, "Dashboard");
            ui.selectable_value(&mut state.current_tab, Tab::JobSearch, "Job Search");
            ui.selectable_value(&mut state.current_tab, Tab::Applications, "Applications");
            ui.selectable_value(&mut state.current_tab, Tab::Analytics, "Analytics");
            ui.selectable_value(&mut state.current_tab, Tab::Settings, "Settings");
        });
        
        ui.separator();
        
        match state.current_tab {
            Tab::Dashboard => render_dashboard(ui, state),
            Tab::JobSearch => render_job_search(ui, state),
            Tab::Applications => render_applications(ui, state),
            Tab::Analytics => render_analytics(ui, state),
            Tab::Settings => render_settings(ui, state),
        }
    });
    
    // Show modals if needed
    if state.show_settings {
        render_settings_modal(ctx, state);
    }
    
    if state.show_about {
        render_about_modal(ctx, state);
    }
    
    if state.show_onboarding && !state.onboarding_complete {
        render_onboarding(ctx, state);
    }
    
    // Show messages
    if let Some(ref msg) = state.success_message {
        egui::Window::new("Success")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(msg);
                if ui.button("OK").clicked() {
                    state.success_message = None;
                }
            });
    }
    
    if let Some(ref msg) = state.error_message {
        egui::Window::new("Error")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(msg);
                if ui.button("OK").clicked() {
                    state.error_message = None;
                }
            });
    }
}

fn render_dashboard(ui: &mut egui::Ui, state: &mut AppState) {
    ui.heading("Dashboard");
    ui.separator();
    
    // Dashboard widgets
    ui.horizontal(|ui| {
        ui.group(|ui| {
            ui.label("Applications Sent");
            ui.heading(state.stats.applications_sent.to_string());
        });
        
        ui.group(|ui| {
            ui.label("Interviews Scheduled");
            ui.heading(state.stats.interviews_scheduled.to_string());
        });
        
        ui.group(|ui| {
            ui.label("Response Rate");
            ui.heading(format!("{}%", state.stats.response_rate));
        });
    });
    
    ui.separator();
    ui.heading("Recent Activity");
    // ... Activity list
}

fn render_job_search(ui: &mut egui::Ui, state: &mut AppState) {
    ui.heading("Job Search");
    ui.separator();
    
    ui.horizontal(|ui| {
        ui.label("Keywords:");
        ui.text_edit_singleline(&mut state.search_query);
        ui.label("Location:");
        ui.text_edit_singleline(&mut state.search_location);
        if ui.button("Search").clicked() {
            state.search_jobs();
        }
    });
    
    ui.separator();
    
    // Job results
    egui::ScrollArea::vertical().show(ui, |ui| {
        for job in &state.job_results {
            render_job_card(ui, job);
        }
    });
}

fn render_job_card(ui: &mut egui::Ui, job: &crate::job_boards::JobListing) {
    ui.group(|ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.heading(&job.title);
                ui.label(&job.company);
                ui.label(&job.location);
            });
            
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Apply").clicked() {
                    // Trigger application process
                }
                if ui.button("Save").clicked() {
                    // Save job for later
                }
            });
        });
        
        ui.label(&job.description);
    });
}

fn render_applications(ui: &mut egui::Ui, state: &mut AppState) {
    ui.heading("Applications");
    ui.separator();
    
    // Application list
    egui::ScrollArea::vertical().show(ui, |ui| {
        for app in &state.applications {
            render_application_card(ui, app);
        }
    });
}

fn render_application_card(ui: &mut egui::Ui, app: &crate::app::tracking::ApplicationRecord) {
    ui.group(|ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.heading(&app.job_title);
                ui.label(&app.company);
                ui.label(&app.location);
                ui.label(format!("Applied: {}", app.date_applied.format("%Y-%m-%d")));
            });
            
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("{:?}", app.status));
                if ui.button("View").clicked() {
                    // Show application details
                }
            });
        });
    });
}

fn render_analytics(ui: &mut egui::Ui, state: &mut AppState) {
    ui.heading("Analytics");
    ui.separator();
    
    // Analytics dashboard
    ui.heading("Application Statistics");
    ui.horizontal(|ui| {
        ui.group(|ui| {
            ui.label("Total Applications");
            ui.heading(state.stats.applications_sent.to_string());
        });
        
        ui.group(|ui| {
            ui.label("Interviews");
            ui.heading(state.stats.interviews_scheduled.to_string());
        });
        
        ui.group(|ui| {
            ui.label("Offers");
            ui.heading(state.stats.offers_received.to_string());
        });
    });
    
    // More analytics widgets...
}

fn render_settings(ui: &mut egui::Ui, state: &mut AppState) {
    ui.heading("Settings");
    ui.separator();
    
    // Settings form
    ui.heading("User Information");
    ui.horizontal(|ui| {
        ui.label("Name:");
        ui.text_edit_singleline(&mut state.config.user.name);
    });
    
    ui.horizontal(|ui| {
        ui.label("Email:");
        ui.text_edit_singleline(&mut state.config.user.email);
    });
    
    ui.horizontal(|ui| {
        ui.label("Phone:");
        ui.text_edit_singleline(&mut state.config.user.phone);
    });
    
    ui.horizontal(|ui| {
        ui.label("Location:");
        ui.text_edit_singleline(&mut state.config.user.location);
    });
    
    ui.separator();
    
    ui.heading("Job Preferences");
    ui.horizontal(|ui| {
        ui.label("Job Titles (comma-separated):");
        ui.text_edit_singleline(&mut state.job_titles_input);
    });
    
    ui.horizontal(|ui| {
        ui.label("Locations (comma-separated):");
        ui.text_edit_singleline(&mut state.locations_input);
    });
    
    ui.checkbox(&mut state.config.job_preferences.remote_only, "Remote only");
    
    ui.horizontal(|ui| {
        ui.label("Avoid Keywords (comma-separated):");
        ui.text_edit_singleline(&mut state.avoid_keywords_input);
    });
    
    ui.horizontal(|ui| {
        ui.label("Avoid Companies (comma-separated):");
        ui.text_edit_singleline(&mut state.avoid_companies_input);
    });
    
    ui.separator();
    
    ui.heading("AI Settings");
    egui::ComboBox::from_label("Provider")
        .selected_text(&state.config.ai_settings.provider)
        .show_ui(ui, |ui| {
            ui.selectable_value(
                &mut state.config.ai_settings.provider,
                "openrouter".to_string(),
                "OpenRouter".to_string(),
            );
            ui.selectable_value(
                &mut state.config.ai_settings.provider,
                "z-ai".to_string(),
                "Z.ai".to_string(),
            );
            ui.selectable_value(
                &mut state.config.ai_settings.provider,
                "ollama".to_string(),
                "Ollama".to_string(),
            );
            ui.selectable_value(
                &mut state.config.ai_settings.provider,
                "huggingface".to_string(),
                "Hugging Face".to_string(),
            );
        });
    
    ui.label("Model:");
    ui.text_edit_singleline(&mut state.config.ai_settings.model);
    
    if state.config.ai_settings.provider != "ollama" && state.config.ai_settings.provider != "z-ai" {
        ui.label("API Key:");
        ui.text_edit_singleline(&mut state.api_key_input);
    }
    
    ui.separator();
    
    // Save Button
    if ui.button("Save Settings").clicked() {
        // Process inputs
        state.config.job_preferences.keywords = state.job_titles_input
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        
        state.config.job_preferences.locations = state.locations_input
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        
        state.config.job_preferences.avoid_keywords = state.avoid_keywords_input
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        
        state.config.job_preferences.avoid_companies = state.avoid_companies_input
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        
        if !state.api_key_input.is_empty() {
            state.config.ai_settings.api_key = Some(state.api_key_input.clone());
        }
        
        // Save configuration
        if let Err(e) = state.config.save() {
            state.error_message = Some(format!("Failed to save settings: {}", e));
        } else {
            state.success_message = Some("Settings saved successfully".to_string());
        }
    }
}

fn render_settings_modal(ctx: &egui::Context, state: &mut AppState) {
    let mut open = true;
    
    egui::Window::new("Settings")
        .open(&mut open)
        .show(ctx, |ui| {
            render_settings(ui, state);
            
            ui.separator();
            
            if ui.button("Close").clicked() {
                state.show_settings = false;
            }
        });
    
    if !open {
        state.show_settings = false;
    }
}

fn render_about_modal(ctx: &egui::Context, state: &mut AppState) {
    let mut open = true;
    
    egui::Window::new("About TC_PickMeApply")
        .open(&mut open)
        .show(ctx, |ui| {
            ui.heading("TC_PickMeApply");
            ui.label("Version: 0.1.0");
            ui.label("Automated Job Application Tool");
            ui.separator();
            ui.label("Created by ThunderConstellations");
            ui.label("Licensed under MIT");
            ui.separator();
            if ui.button("Close").clicked() {
                state.show_about = false;
            }
        });
    
    if !open {
        state.show_about = false;
    }
}

fn render_onboarding(ctx: &egui::Context, state: &mut AppState) {
    let mut open = true;
    
    egui::Window::new("Welcome to TC_PickMeApply")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            match state.onboarding_step {
                crate::app::onboarding::OnboardingStep::Welcome => {
                    ui.heading("Welcome to TC_PickMeApply!");
                    ui.separator();
                    ui.label("This wizard will help you set up the application for automated job searching.");
                    ui.label("Let's get started with your profile information.");
                },
                crate::app::onboarding::OnboardingStep::ProfileSetup => {
                    ui.heading("Profile Setup");
                    ui.separator();
                    
                    ui.label("Name:");
                    ui.text_edit_singleline(&mut state.config.user.name);
                    
                    ui.label("Email:");
                    ui.text_edit_singleline(&mut state.config.user.email);
                    
                    ui.label("Phone:");
                    ui.text_edit_singleline(&mut state.config.user.phone);
                    
                    ui.label("Location:");
                    ui.text_edit_singleline(&mut state.config.user.location);
                    
                    ui.label("Resume Path:");
                    ui.horizontal(|ui| {
                        ui.text_edit_singleline(&mut state.config.user.resume_path);
                        if ui.button("Browse").clicked() {
                            if let Some(path) = rfd::FileDialog::new().pick_file() {
                                state.config.user.resume_path = path.display().to_string();
                            }
                        }
                    });
                },
                crate::app::onboarding::OnboardingStep::JobPreferences => {
                    ui.heading("Job Preferences");
                    ui.separator();
                    
                    ui.label("What job titles are you interested in? (comma-separated)");
                    ui.text_edit_singleline(&mut state.job_titles_input);
                    
                    ui.label("Where are you looking for jobs? (comma-separated)");
                    ui.text_edit_singleline(&mut state.locations_input);
                    
                    ui.checkbox(&mut state.config.job_preferences.remote_only, "I'm open to remote positions");
                    
                    ui.label("Any keywords to avoid? (comma-separated)");
                    ui.text_edit_singleline(&mut state.avoid_keywords_input);
                    
                    ui.label("Any companies to avoid? (comma-separated)");
                    ui.text_edit_singleline(&mut state.avoid_companies_input);
                },
                crate::app::onboarding::OnboardingStep::AISetup => {
                    ui.heading("AI Setup");
                    ui.separator();
                    
                    ui.label("Choose your preferred AI provider:");
                    
                    egui::ComboBox::from_label("Provider")
                        .selected_text(&state.config.ai_settings.provider)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut state.config.ai_settings.provider,
                                "openrouter".to_string(),
                                "OpenRouter".to_string(),
                            );
                            ui.selectable_value(
                                &mut state.config.ai_settings.provider,
                                "z-ai".to_string(),
                                "Z.ai (Free)".to_string(),
                            );
                            ui.selectable_value(
                                &mut state.config.ai_settings.provider,
                                "ollama".to_string(),
                                "Ollama".to_string(),
                            );
                            ui.selectable_value(
                                &mut state.config.ai_settings.provider,
                                "huggingface".to_string(),
                                "Hugging Face".to_string(),
                            );
                        });
                    
                    ui.label("Model:");
                    ui.text_edit_singleline(&mut state.config.ai_settings.model);
                    
                    if state.config.ai_settings.provider != "ollama" && state.config.ai_settings.provider != "z-ai" {
                        ui.label("API Key:");
                        ui.text_edit_singleline(&mut state.api_key_input);
                    }
                },
                crate::app::onboarding::OnboardingStep::FirebaseSetup => {
                    ui.heading("Firebase Setup (Optional)");
                    ui.separator();
                    
                    ui.label("Firebase enables cloud storage of your applications and sync across devices.");
                    ui.label("This is optional but recommended for a better experience.");
                    
                    ui.checkbox(&mut state.use_firebase, "Use Firebase");
                    
                    if state.use_firebase {
                        ui.label("Firebase API Key:");
                        ui.text_edit_singleline(&mut state.firebase_config.api_key);
                        
                        ui.label("Database URL:");
                        ui.text_edit_singleline(&mut state.firebase_config.database_url);
                        
                        ui.label("Project ID:");
                        ui.text_edit_singleline(&mut state.firebase_config.project_id);
                    }
                },
                crate::app::onboarding::OnboardingStep::Complete => {
                    ui.heading("Setup Complete!");
                    ui.separator();
                    
                    ui.label("You're all set to start using TC_PickMeApply.");
                    ui.label("Here's what will happen next:");
                    ui.label("1. The app will search for jobs matching your preferences");
                    ui.label("2. It will generate customized resumes and cover letters");
                    ui.label("3. It will automatically apply to jobs on your behalf");
                    ui.label("4. You can track applications and prepare for interviews");
                    
                    ui.label("Click 'Get Started' to begin your job search journey!");
                },
            }
            
            ui.separator();
            
            // Navigation buttons
            ui.horizontal(|ui| {
                if state.onboarding_step != crate::app::onboarding::OnboardingStep::Welcome {
                    if ui.button("Back").clicked() {
                        state.onboarding_step = state.onboarding_step.prev();
                    }
                }
                
                if state.onboarding_step != crate::app::onboarding::OnboardingStep::Complete {
                    if ui.button("Next").clicked() {
                        state.onboarding_step = state.onboarding_step.next();
                    }
                } else {
                    if ui.button("Get Started").clicked() {
                        state.complete_onboarding();
                    }
                }
            });
        });
    
    if !open {
        state.show_onboarding = false;
    }
}
