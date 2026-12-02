use colorize::AnsiColor;

pub fn license_show() {
    let license = format!(
        "
   Copyright (C) 2026, {} 

   Licensed under the Apache License, Version 2.0 (the 'License');
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an 'AS IS' BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License. ",
        "Float314".blue().bold()
    );

    println!(
        "Biblicli is licensed under the {}. \n{license}",
        "Apache 2.0 License".yellow().bold()
    )
}

pub fn info_cli() {
    println!("Biblicli - Read bible in your own terminal!");
}
