// The source catalog: its keys and parameters type every other language.
const en = {
  "error.unknown": "Something went wrong.",
  "error.not_found": "This could not be found.",
  "error.method_not_allowed": "This action is not available.",
  "error.internal_error": "The server failed. Try again later.",
  "error.unavailable": "The server is busy. Try again in a moment.",
  "error.invalid_request": "The request could not be read.",
  "error.invalid_credentials": "Wrong email or password.",
  "error.unauthenticated": "Sign in to continue.",
  "error.registration_closed": "Registration is closed.",
  "error.invalid_setup_token": "The setup token is wrong.",
  "error.email_taken": "This email is already registered.",
  "error.already_exists": "This already exists.",
  "error.invalid_email": "Enter a valid email address.",
  "error.password_too_short": "Use at least 12 characters.",
  "error.password_too_long": "Use at most 128 characters.",
  "error.password_is_email": "The password cannot be your email.",
} as const;

export { en };
