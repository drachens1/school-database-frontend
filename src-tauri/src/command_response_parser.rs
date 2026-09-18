use school_database_common::command_response::CommandResponse;

pub struct CommandResponseParser;
impl CommandResponseParser {
    pub fn parse_response(data: &[u8]) -> Result<CommandResponse, String> {
        let text = String::from_utf8(data.to_vec())
            .map_err(|e| format!("Failed to parse response {}", e))?;
        
        if text.trim().eq_ignore_ascii_case("pong") {
            return Ok(CommandResponse::Pong)
        }
        else if text.trim().eq_ignore_ascii_case("authorised") {
            return Ok(CommandResponse::Authorised)
        }
        else if text.trim().eq_ignore_ascii_case("unauthorised") {
            return Ok(CommandResponse::UnAuthorised)
        }

        Err("Not valid".to_string())
    }
}

