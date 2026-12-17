use serde::de::DeserializeOwned;
use std::fs;

/*
En Rust, cuando escribes una función genérica con <T> (next_id<T>),
el compilador no sabe nada sobre T (podría ser un Movement, un Budget,
un número o un String). Si intentaras escribir item.id directamente
dentro de next_id, Rust te daría un error porque no tiene garantía de
que T posea ese campo.

Esto se resuelve con un "trait": HasId
*/

pub trait HasId {
    fn id(&self) -> u64;
    /*  
    Cualquier tipo que firme este contrato promete 
    tener una función llamada .id() que devuelve un u64".
    */
}

pub fn next_id<T>(path: &str) -> u64
where
    T: DeserializeOwned + HasId,
{
    let contenido = fs::read_to_string(path).unwrap_or_else(|_| "[]".to_string());
    let items: Vec<T> = serde_json::from_str(&contenido).unwrap_or_default();

    items.iter().map(|item| item.id()).max().unwrap_or(0) + 1
}
