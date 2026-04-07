pub struct Matrix {
    data : Vec<Vec<f32>> 
}

impl Matrix {
    pub fn new(data : Vec<Vec<f32>>) -> Self {
        Self {data}
    }

    pub fn sum_rows(&self) -> Vec<f32> {
        let mut sum_vec = vec![0.0; self.data[0].len()];
        for vec in self.data.iter() {
            for i in 0..vec.len() {
                sum_vec[i] += vec[i];
            }
        }

        sum_vec
    }
}