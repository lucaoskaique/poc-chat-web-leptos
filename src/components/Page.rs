use leptos::prelude::*;

#[component]
pub fn Page(children: Children) -> impl IntoView {
    view! { <div class="overflow-x-hidden bg-white dark:bg-black">{children()} </div> }
}
