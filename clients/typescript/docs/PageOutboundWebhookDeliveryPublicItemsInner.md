
# PageOutboundWebhookDeliveryPublicItemsInner


## Properties

Name | Type
------------ | -------------
`attempt_count` | number
`created_at` | Date
`delivered_at` | Date
`endpoint_id` | string
`event_type` | string
`http_status` | number
`id` | string
`job_id` | string
`last_error` | string
`payload` | object
`project_id` | string
`response_body` | string
`status` | string
`updated_at` | Date

## Example

```typescript
import type { PageOutboundWebhookDeliveryPublicItemsInner } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "attempt_count": null,
  "created_at": null,
  "delivered_at": null,
  "endpoint_id": null,
  "event_type": null,
  "http_status": null,
  "id": null,
  "job_id": null,
  "last_error": null,
  "payload": null,
  "project_id": null,
  "response_body": null,
  "status": null,
  "updated_at": null,
} satisfies PageOutboundWebhookDeliveryPublicItemsInner

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as PageOutboundWebhookDeliveryPublicItemsInner
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


