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
  "error.origin_refused": "This address is not allowed to make changes.",
  "error.invalid_csrf_token": "Your session changed. Reload the page and try again.",
  "error.unsupported_media_type": "The request could not be read.",
  "error.too_many_requests": "Too many attempts. Wait a while and try again.",
  "error.payload_too_large": "This is too large to send.",
} as const;

export { en };
