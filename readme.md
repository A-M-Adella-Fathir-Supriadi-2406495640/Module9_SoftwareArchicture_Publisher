# Tutorial 8 - Understanding Publisher and Message Broker

## Jawaban Pertanyaan

### a. Berapa banyak data yang dikirim oleh program publisher dalam satu kali jalan?
Berdasarkan kode pada fungsi `main()`, program publisher akan mengirimkan **5 buah pesan** (data) ke message broker. Hal ini terlihat dari pemanggilan metode `p.publish_event` yang dilakukan sebanyak lima kali untuk mengirimkan objek `UserCreatedEventMessage` dengan `user_id` dari "1" sampai dengan "5".

### b. Apa artinya URL "amqp://guest:guest@localhost:5672" sama dengan yang ada di program subscriber?
Artinya, kedua program tersebut (Publisher dan Subscriber) menggunakan **titik akhir (endpoint) yang sama** untuk berkomunikasi dengan Message Broker. 
* **Publisher** bertindak sebagai pengirim pesan ke broker di alamat tersebut.
* **Subscriber** bertindak sebagai penerima (pendengar) pesan dari broker di alamat yang sama.
Keduanya harus terhubung ke host, port, dan menggunakan kredensial yang sama agar pesan yang dikirim oleh Publisher dapat diterima oleh Subscriber melalui perantara RabbitMQ.

---