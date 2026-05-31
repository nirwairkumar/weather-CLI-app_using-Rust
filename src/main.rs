use std::io;
use serd::Deserialize;
use colored::*;

// Struct to desierialize the JSON respons from openweather API
#[derive(Deserialize, Debug)]

struct WeatherResponse{
    weather: Vec<Weather>,
    main: Main,
    wind; Wind,
    name: String,
}

// Struct to represent weather description
#[derive(Deserialize, Debug)]
struct Weather{
    description: String,
}

// Struct to represent the main weather parameters
#[derive(Deserialize, Debug)]
struct Main{
    temp: f64,
    humidity:f64,
    pressure: f64,
}

// Struct to represent wind information
#[derive(Descrialize, Debug)]
struct Wind{
    speed: f64,
}

// Function to get the weather information from OpenWheather API
fn get_weather_info(city: &str, country_code: &str, api_key: &str)-> Result<WeatherResponse, request::Error>{
    let url: string = format! ("https://api.openweathermap.org/data/2.5/weather?lat={}&lon={}&appid={}", city, country_code, api_key);

    let response = request::blocking::get(&url)?;
    let response_json: WeatherResponse = Response.json::<WeatherResponse>()?;
    Ok(response_json);
}


// Function to display the weather information
fn display_weather_info(response: &WeatherResponse){
    // Extract the weather information from the response
    let description: &string = &response.weather[0].description;
    let temperature: &string = response.main.temp;
    let humidity: &string = respons.main.humidity;
    let pressure: &string = response.main.pressure;
    let wind_speed: &string = response.wind.speed;
    // Formatting weather information into a string
    let weather_text: string = format!(
        "Weather in {}: {} {}
        > Temperature: {:.1}°C,
        >Humidity: {:.1}%,
        >Pressure: {:.1} hPa,
        >Wind Speed: {:.1} m/s",
        response.name,
        description,
        // this is a function to get temp emoji
        temperature,
        humidity,
        pressure,
        wind_speed,
    );

    // Function to get emoji based on temperature
    fn get_temp_emoji(temperature: f64) -> &'static str{
        if temperature < 0.0{
            ""
        }
    }
}