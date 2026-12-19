# API requests

> Send requests from `.http` files, and import Postman collections.

## Write requests

Put requests in a file ending `.http` or `.rest`, separated by `###`:

```http
@api = http://localhost:8000

### List orders
GET {{api}}/orders
Accept: application/json

### Add an order
POST {{api}}/orders
Content-Type: application/json
Authorization: Basic ann secret

{"customer": "Amara", "total": 42.5}
```

## Send

Click **▶ Send** above a request, or press **Ctrl+Enter** (**⌘+Enter** on macOS) inside it. The status, headers and body open below; JSON is laid out and highlighted.

## Import from Postman

Export the collection as **Collection v2.1**, then choose **File → Import Postman Collection…**. It becomes a `.http` file in your project. Scripts, tests, environments and file uploads are not imported.

> The file holds any tokens and passwords the collection held, so check it before you commit it.
